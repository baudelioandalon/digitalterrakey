use crate::catalog::{CatalogError, DtkCatalogStore};
use crate::mmdb::OfflineMmdbLocator;
use crate::queues::{PriorityIngestQueues, PriorityMessage, RamIpTokenBucket};
use crate::ring_stream::InMemoryRingSink;
use crate::routes::HttpError;
use crate::storage::PublicStore;
use axum::http::StatusCode;
use digitalterrakey_crypto::{
    architect_v1_spec_sha256_hex, verify_stateless_token, BeaconSigner, CryptoError,
};
use digitalterrakey_domain::{
    ArchitectVersionManifest, BasinRegistrationRequest, BasinRegistrationResult, SecurityTier,
    SignedCatalogManifest, SpatialPointZoom, StatelessTokenClaims, StreamBasinSpec,
    StreamDeltaEnvelope, StreamTickMessage, TwoCharFragment, ARCHITECT_VERSION, DEFAULT_WORLD_ID,
    DTK_STREAM_TOKEN_PREFIX,
};
use digitalterrakey_ingestors::{seed_default_lighthouses, FaceCheckVerifier, IngestMessage};
use digitalterrakey_wave::WaveEngine;
use rand_core::{OsRng, RngCore};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::net::IpAddr;
use std::sync::atomic::AtomicU64;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use subtle::ConstantTimeEq;
use tokio::sync::{broadcast, mpsc, Mutex, RwLock};
use uuid::Uuid;
use zeroize::{Zeroize, ZeroizeOnDrop};

pub type ForgePick = TwoCharFragment;

fn current_unix_sec() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn normalize_key_sha256(raw: &str) -> String {
    if raw.len() == 64 && raw.bytes().all(|b| b.is_ascii_hexdigit()) {
        raw.to_lowercase()
    } else {
        sha256_hex(raw)
    }
}

fn parse_hex64_pubkey(raw: &str, source: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.len() != 64 || !trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!(
            "invalid {source}: expected 64-char hex Ed25519 public key"
        ));
    }
    Ok(trimmed.to_ascii_lowercase())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeMode {
    Primary,
    Relay,
}

impl NodeMode {
    pub fn parse(raw: &str) -> Result<Self, String> {
        let trimmed = raw.trim();
        if trimmed.eq_ignore_ascii_case("primary") {
            Ok(Self::Primary)
        } else if trimmed.eq_ignore_ascii_case("relay") {
            Ok(Self::Relay)
        } else {
            Err(format!(
                "invalid node mode '{raw}', expected 'primary' or 'relay'"
            ))
        }
    }
}

#[derive(Clone)]
pub struct AppConfig {
    pub bind_addr: String,
    pub db_path: String,
    pub catalog_path: String,
    pub world_id: String,
    pub genesis_unix_sec: i64,
    pub archive_pulses_to_sqlite: bool,
    pub node_mode: NodeMode,
    pub upstream_url: Option<String>,
    pub expected_beacon_pubkey_hex: Option<String>,
    pub beacon_seed: [u8; 32],
    pub api_key_sha256_hashes: HashSet<String>,
    pub admin_key_sha256: Option<String>,
    pub allow_anonymous_derive: bool,
    pub facecheck_secrets: HashMap<String, String>,
    pub enable_live_ingestors: bool,
    pub mmdb_path: Option<String>,
    pub trusted_proxies: Vec<IpAddr>,
    pub cors_origins: Vec<String>,
}

impl fmt::Debug for AppConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppConfig")
            .field("bind_addr", &self.bind_addr)
            .field("db_path", &self.db_path)
            .field("catalog_path", &self.catalog_path)
            .field("world_id", &self.world_id)
            .field("genesis_unix_sec", &self.genesis_unix_sec)
            .field("archive_pulses_to_sqlite", &self.archive_pulses_to_sqlite)
            .field("node_mode", &self.node_mode)
            .field("upstream_url", &self.upstream_url)
            .field("expected_beacon_pubkey_hex", &self.expected_beacon_pubkey_hex)
            .field("beacon_seed", &"[REDACTED]")
            .field("api_key_sha256_hashes", &"[REDACTED]")
            .field("admin_key_sha256", &"[REDACTED]")
            .field("allow_anonymous_derive", &self.allow_anonymous_derive)
            .field("facecheck_secrets", &"[REDACTED]")
            .field("enable_live_ingestors", &self.enable_live_ingestors)
            .field("mmdb_path", &self.mmdb_path)
            .field("trusted_proxy_count", &self.trusted_proxies.len())
            .field("cors_origins", &self.cors_origins)
            .finish()
    }
}

impl Drop for AppConfig {
    fn drop(&mut self) {
        self.beacon_seed.zeroize();
        self.admin_key_sha256.zeroize();
        for secret in self.facecheck_secrets.values_mut() {
            secret.zeroize();
        }
    }
}

impl AppConfig {
    pub fn in_memory_for_test() -> Self {
        let mut fc = HashMap::new();
        fc.insert("fc-test".into(), "test-fc-secret".into());
        let mut keys = HashSet::new();
        keys.insert(sha256_hex("test-api-key"));
        Self {
            bind_addr: "127.0.0.1:0".into(),
            db_path: ":memory:".into(),
            catalog_path: ":memory:".into(),
            world_id: DEFAULT_WORLD_ID.into(),
            genesis_unix_sec: 1_796_600_000,
            archive_pulses_to_sqlite: true,
            node_mode: NodeMode::Primary,
            upstream_url: None,
            expected_beacon_pubkey_hex: None,
            beacon_seed: [77u8; 32],
            api_key_sha256_hashes: keys,
            admin_key_sha256: None,
            allow_anonymous_derive: false,
            facecheck_secrets: fc,
            enable_live_ingestors: false,
            mmdb_path: None,
            trusted_proxies: Vec::new(),
            cors_origins: Vec::new(),
        }
    }

    pub fn from_env() -> Result<Self, String> {
        Self::from_lookup(|k| std::env::var(k).ok())
    }

    pub fn from_lookup<F>(lookup: F) -> Result<Self, String>
    where
        F: Fn(&str) -> Option<String>,
    {
        let bind_addr = lookup("DIGITALTERRAKEY_BIND").unwrap_or_else(|| "0.0.0.0:8080".into());
        let db_path =
            lookup("DIGITALTERRAKEY_DB_PATH").unwrap_or_else(|| "digitalterrakey_public.db".into());
        let catalog_path = lookup("DIGITALTERRAKEY_CATALOG_PATH")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "digitalterrakey_catalog.db".into());
        let world_id = lookup("DIGITALTERRAKEY_WORLD_ID")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| DEFAULT_WORLD_ID.into());
        let genesis_unix_sec = lookup("DIGITALTERRAKEY_GENESIS_UNIX_SEC")
            .and_then(|v| v.trim().parse::<i64>().ok())
            .unwrap_or_else(current_unix_sec);
        let archive_pulses_to_sqlite = lookup("DIGITALTERRAKEY_ARCHIVE_SQLITE")
            .map(|v| {
                let t = v.trim();
                t.eq_ignore_ascii_case("true") || t == "1"
            })
            .unwrap_or(false);
        let node_mode = match lookup("DIGITALTERRAKEY_NODE_MODE") {
            Some(v) if !v.trim().is_empty() => {
                NodeMode::parse(&v).map_err(|e| format!("DIGITALTERRAKEY_NODE_MODE: {e}"))?
            }
            _ => NodeMode::Primary,
        };
        let upstream_url = lookup("DIGITALTERRAKEY_UPSTREAM_URL")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let expected_beacon_pubkey_hex = match lookup("DIGITALTERRAKEY_EXPECTED_BEACON_PUBKEY_HEX") {
            Some(raw) if !raw.trim().is_empty() => Some(parse_hex64_pubkey(
                &raw,
                "DIGITALTERRAKEY_EXPECTED_BEACON_PUBKEY_HEX",
            )?),
            _ => None,
        };
        let mut beacon_seed = [0u8; 32];
        if let Some(hex_seed) = lookup("DIGITALTERRAKEY_BEACON_SEED_HEX") {
            if let Ok(bytes) = hex::decode(hex_seed) {
                if bytes.len() == 32 {
                    beacon_seed.copy_from_slice(&bytes);
                }
            }
        }
        if beacon_seed == [0u8; 32] {
            OsRng.fill_bytes(&mut beacon_seed);
        }
        let api_key_sha256_hashes = lookup("DIGITALTERRAKEY_API_KEYS")
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(normalize_key_sha256)
            .collect();
        let admin_key_sha256 = lookup("DIGITALTERRAKEY_ADMIN_KEY")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .map(|s| normalize_key_sha256(&s));
        let allow_anonymous_derive = lookup("DIGITALTERRAKEY_ALLOW_ANONYMOUS_DERIVE")
            .map(|v| v == "true" || v == "1")
            .unwrap_or(false);
        let mut facecheck_secrets = HashMap::new();
        if let Some(raw) = lookup("DIGITALTERRAKEY_FACECHECK_SECRETS") {
            for pair in raw.split(',') {
                if let Some((k, v)) = pair.split_once(':') {
                    facecheck_secrets.insert(k.trim().to_string(), v.trim().to_string());
                }
            }
        }
        let enable_live_ingestors = lookup("DIGITALTERRAKEY_ENABLE_LIVE_INGESTORS")
            .map(|v| v != "false" && v != "0")
            .unwrap_or(true);
        let mmdb_path = lookup("DIGITALTERRAKEY_MMDB_PATH")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let mut trusted_proxies = Vec::new();
        if let Some(raw) = lookup("DIGITALTERRAKEY_TRUSTED_PROXIES") {
            for item in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                let ip: IpAddr = item
                    .parse()
                    .map_err(|_| "DIGITALTERRAKEY_TRUSTED_PROXIES: invalid IP address".to_string())?;
                trusted_proxies.push(ip);
            }
        }
        let cors_origins = lookup("DIGITALTERRAKEY_CORS_ORIGINS")
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect();
        Ok(Self {
            bind_addr,
            db_path,
            catalog_path,
            world_id,
            genesis_unix_sec,
            archive_pulses_to_sqlite,
            node_mode,
            upstream_url,
            expected_beacon_pubkey_hex,
            beacon_seed,
            api_key_sha256_hashes,
            admin_key_sha256,
            allow_anonymous_derive,
            facecheck_secrets,
            enable_live_ingestors,
            mmdb_path,
            trusted_proxies,
            cors_origins,
        })
    }

    pub fn apply_cli_args<I>(&mut self, args: I) -> Result<(), String>
    where
        I: IntoIterator<Item = String>,
    {
        let mut iter = args.into_iter();
        while let Some(arg) = iter.next() {
            if let Some(val) = arg.strip_prefix("--mode=") {
                self.set_node_mode_str(val)?;
            } else if arg == "--mode" {
                let val = iter
                    .next()
                    .ok_or_else(|| "--mode requires 'primary' or 'relay'".to_string())?;
                self.set_node_mode_str(&val)?;
            } else if let Some(val) = arg.strip_prefix("--upstream=") {
                self.set_upstream_str(val)?;
            } else if arg == "--upstream" {
                let val = iter
                    .next()
                    .ok_or_else(|| "--upstream requires an HTTP(S) URL".to_string())?;
                self.set_upstream_str(&val)?;
            } else if let Some(val) = arg.strip_prefix("--expected-pubkey=") {
                self.set_expected_pubkey_str(val)?;
            } else if arg == "--expected-pubkey" {
                let val = iter
                    .next()
                    .ok_or_else(|| "--expected-pubkey requires a 64-char hex key".to_string())?;
                self.set_expected_pubkey_str(&val)?;
            } else {
                return Err(format!("unknown CLI argument: {arg}"));
            }
        }
        Ok(())
    }

    fn set_node_mode_str(&mut self, val: &str) -> Result<(), String> {
        self.node_mode = NodeMode::parse(val)
            .map_err(|_| format!("invalid --mode '{val}', expected 'primary' or 'relay'"))?;
        Ok(())
    }

    fn set_upstream_str(&mut self, val: &str) -> Result<(), String> {
        let trimmed = val.trim();
        if trimmed.is_empty() {
            return Err("--upstream must not be empty".to_string());
        }
        self.upstream_url = Some(trimmed.to_string());
        Ok(())
    }

    fn set_expected_pubkey_str(&mut self, val: &str) -> Result<(), String> {
        let trimmed = val.trim();
        if trimmed.is_empty() {
            return Err("--expected-pubkey must not be empty".to_string());
        }
        let normalized = parse_hex64_pubkey(trimmed, "--expected-pubkey")?;
        self.expected_beacon_pubkey_hex = Some(normalized);
        Ok(())
    }
}

pub fn sha256_hex(input: &str) -> String {
    let mut h = Sha256::new();
    h.update(input.as_bytes());
    hex::encode(h.finalize())
}

pub struct ForgeSession {
    pub session_token: String,
    pub expires_at_sec: i64,
    pub picks: Vec<TwoCharFragment>,
    pub max_tier: SecurityTier,
    pub last_point: Option<SpatialPointZoom>,
    pub client_commitments: Vec<[u8; 32]>,
}

impl Zeroize for ForgeSession {
    fn zeroize(&mut self) {
        self.session_token.zeroize();
        self.expires_at_sec.zeroize();
        for pick in &mut self.picks {
            *pick = TwoCharFragment::new('0', 'a').expect("valid fallback fragment");
        }
        self.picks.clear();
        self.max_tier = SecurityTier::T1Orbit;
        if let Some(ref mut pt) = self.last_point {
            pt.lat.zeroize();
            pt.lon.zeroize();
            pt.zoom.zeroize();
        }
        self.last_point = None;
        self.client_commitments.zeroize();
    }
}

impl Drop for ForgeSession {
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for ForgeSession {}

pub struct AppState {
    pub config: AppConfig,
    pub catalog: Mutex<DtkCatalogStore>,
    pub cached_catalog: RwLock<SignedCatalogManifest>,
    pub upstream_catalog: RwLock<Option<SignedCatalogManifest>>,
    pub ring: RwLock<InMemoryRingSink>,
    pub store: Mutex<PublicStore>,
    pub wave: Mutex<WaveEngine>,
    pub signer: BeaconSigner,
    pub last_pulse_hash: Mutex<[u8; 32]>,
    pub last_tick: Mutex<i64>,
    pub ingest_tx: mpsc::Sender<IngestMessage>,
    pub ingest_rx: Mutex<Option<mpsc::Receiver<IngestMessage>>>,
    pub verified_tx: mpsc::Sender<PriorityMessage>,
    pub verified_rx: Mutex<Option<mpsc::Receiver<PriorityMessage>>>,
    pub public_mcp_tx: mpsc::Sender<PriorityMessage>,
    pub public_mcp_rx: Mutex<Option<mpsc::Receiver<PriorityMessage>>>,
    pub mmdb: Arc<OfflineMmdbLocator>,
    pub mcp_rate_limiter: Mutex<RamIpTokenBucket>,
    pub revoked_key_ids: RwLock<HashSet<String>>,
    pub stream_tx: broadcast::Sender<StreamTickMessage>,
    pub delta_tx: broadcast::Sender<StreamDeltaEnvelope>,
    pub mcp_drop_count: AtomicU64,
    pub rate_limit_drop_count: AtomicU64,
    pub facecheck: Mutex<FaceCheckVerifier>,
    pub forge_sessions: Mutex<HashMap<String, ForgeSession>>,
}

impl AppState {
    pub fn new(mut config: AppConfig) -> Result<Arc<Self>, CatalogError> {
        let signer = BeaconSigner::from_seed(config.beacon_seed);
        let is_relay = config.node_mode == NodeMode::Relay;
        if is_relay {
            config.archive_pulses_to_sqlite = false;
        }
        let mmdb = Arc::new(
            OfflineMmdbLocator::from_path(
                config.mmdb_path.as_deref(),
                config.trusted_proxies.clone(),
            )
            .map_err(CatalogError::InvalidInput)?,
        );
        let effective_catalog_path = if is_relay {
            ":memory:"
        } else {
            config.catalog_path.as_str()
        };
        let catalog = DtkCatalogStore::open_and_migrate(
            effective_catalog_path,
            &config.world_id,
            config.genesis_unix_sec,
            &signer,
        )?;
        let cached_catalog = catalog.export_signed_manifest(&signer)?;
        let revoked_key_ids = catalog.list_revoked_key_ids()?;
        let genesis = catalog.genesis()?;
        let buoys = catalog.list_buoy_origins()?;
        let ring = InMemoryRingSink::new(genesis);

        let effective_db_path = if is_relay {
            ":memory:"
        } else {
            config.db_path.as_str()
        };
        let store = PublicStore::open(effective_db_path)?;
        store.upsert_architect_version(&ArchitectVersionManifest {
            version: ARCHITECT_VERSION.to_string(),
            spec_sha256: architect_v1_spec_sha256_hex(),
            published_at_ms: 1_796_558_400_000,
            notes: "Initial DigitalTerraKey Core Architect release: buoys, 1Hz digital tide wave, FaceCheck bio-heartbeats, zoom security tiers.".into(),
        })?;

        let wave = WaveEngine::new(buoys);
        for b in wave.buoy_states() {
            store.upsert_buoy(&b)?;
        }
        for lh in seed_default_lighthouses() {
            store.upsert_lighthouse(&lh)?;
        }

        let mut initial_hash = [0u8; 32];
        let mut initial_tick = 0_i64;
        if config.archive_pulses_to_sqlite {
            if let Some(latest) = store.get_latest_pulse()? {
                if let Ok(bytes) = hex::decode(&latest.pulse_hash) {
                    if bytes.len() == 32 {
                        initial_hash.copy_from_slice(&bytes);
                        initial_tick = latest.tick_unix_sec;
                    }
                }
            }
        }

        let (queues, receivers) = PriorityIngestQueues::new();
        let (stream_tx, _) = broadcast::channel(64);
        let (delta_tx, _) = broadcast::channel(64);
        let facecheck = FaceCheckVerifier::new(config.facecheck_secrets.clone());

        Ok(Arc::new(Self {
            config,
            catalog: Mutex::new(catalog),
            cached_catalog: RwLock::new(cached_catalog),
            upstream_catalog: RwLock::new(None),
            ring: RwLock::new(ring),
            store: Mutex::new(store),
            wave: Mutex::new(wave),
            signer,
            last_pulse_hash: Mutex::new(initial_hash),
            last_tick: Mutex::new(initial_tick),
            ingest_tx: queues.physical_tx,
            ingest_rx: Mutex::new(Some(receivers.physical_rx)),
            verified_tx: queues.verified_tx,
            verified_rx: Mutex::new(Some(receivers.verified_rx)),
            public_mcp_tx: queues.public_mcp_tx,
            public_mcp_rx: Mutex::new(Some(receivers.public_mcp_rx)),
            mmdb,
            mcp_rate_limiter: Mutex::new(RamIpTokenBucket::new()),
            revoked_key_ids: RwLock::new(revoked_key_ids),
            stream_tx,
            delta_tx,
            mcp_drop_count: AtomicU64::new(0),
            rate_limit_drop_count: AtomicU64::new(0),
            facecheck: Mutex::new(facecheck),
            forge_sessions: Mutex::new(HashMap::new()),
        }))
    }

    pub fn priority_queues(&self) -> PriorityIngestQueues {
        PriorityIngestQueues {
            physical_tx: self.ingest_tx.clone(),
            verified_tx: self.verified_tx.clone(),
            public_mcp_tx: self.public_mcp_tx.clone(),
        }
    }

    pub fn mcp_backend(self: &Arc<Self>) -> Arc<crate::mcp_adapter::AppMcpAdapter> {
        Arc::new(crate::mcp_adapter::AppMcpAdapter::new(self.clone()))
    }

    pub async fn verify_stateless_stream_token(
        &self,
        bearer_or_raw: &str,
        required_scope: Option<&str>,
        now_sec: i64,
    ) -> Result<(String, StatelessTokenClaims), HttpError> {
        let trimmed = bearer_or_raw.trim();
        let token = trimmed
            .get(..7)
            .filter(|prefix| prefix.eq_ignore_ascii_case("bearer "))
            .map(|_| trimmed[7..].trim())
            .unwrap_or(trimmed);
        if token.is_empty() {
            return Err(HttpError::new(
                StatusCode::UNAUTHORIZED,
                "INVALID_TOKEN",
                "missing stream token",
            ));
        }

        let (prefix, claims) = verify_stateless_token(token, &self.signer.public_key_hex(), now_sec)
            .map_err(|err| match err {
                CryptoError::TokenExpired => HttpError::new(
                    StatusCode::UNAUTHORIZED,
                    "TOKEN_EXPIRED",
                    "stateless token expired",
                ),
                _ => HttpError::new(
                    StatusCode::UNAUTHORIZED,
                    "INVALID_SIGNATURE",
                    "invalid stateless token",
                ),
            })?;

        if self.revoked_key_ids.read().await.contains(&claims.key_id) {
            return Err(HttpError::new(
                StatusCode::UNAUTHORIZED,
                "TOKEN_REVOKED",
                "stateless token has been revoked",
            ));
        }

        if let Some(scope) = required_scope {
            if !claims.scopes.iter().any(|s| s == scope || s == "*") {
                return Err(HttpError::new(
                    StatusCode::FORBIDDEN,
                    "INSUFFICIENT_SCOPE",
                    "stateless token lacks required scope",
                ));
            }
        }

        Ok((prefix, claims))
    }

    pub async fn register_basin_and_mint_token(
        &self,
        req: BasinRegistrationRequest,
        client_name: &str,
    ) -> Result<BasinRegistrationResult, CatalogError> {
        let client_name = client_name.trim();
        if client_name.is_empty() {
            return Err(CatalogError::InvalidInput(
                "client_name must not be empty".to_string(),
            ));
        }

        let spec = crate::catalog::validate_and_quantize_basin_spec(&StreamBasinSpec {
            basin_id: req.basin_id,
            display_name: req.display_name,
            kind: req.kind,
            expected_hz: req.expected_hz,
            approx_lat: req.approx_lat,
            approx_lon: req.approx_lon,
            approx_country: req.approx_country,
        })?;

        let key_id = format!("bsn-{}", Uuid::new_v4());
        let scopes = vec!["mcp:push".to_string(), "stream:read".to_string()];
        let claims = StatelessTokenClaims {
            key_id: key_id.clone(),
            client_name: client_name.to_string(),
            basin_id: Some(spec.basin_id.clone()),
            scopes: scopes.clone(),
            issued_at_sec: current_unix_sec(),
            expires_at_sec: None,
        };
        let stream_token = self
            .signer
            .mint_stateless_token(DTK_STREAM_TOKEN_PREFIX, &claims)?;
        let token_sha256 = sha256_hex(&stream_token);

        let persisted_spec = {
            let mut catalog = self.catalog.lock().await;
            let persisted = catalog.register_basin_and_key_tx(
                &spec,
                &key_id,
                client_name,
                &token_sha256,
                &scopes,
            )?;
            let manifest = catalog.export_signed_manifest(&self.signer)?;
            *self.cached_catalog.write().await = manifest;
            persisted
        };

        Ok(BasinRegistrationResult {
            basin: persisted_spec,
            stream_token,
            key_id,
            beacon_pubkey_hex: self.signer.public_key_hex(),
        })
    }

    pub async fn revoke_access_key(&self, key_id: &str) -> Result<bool, CatalogError> {
        let revoked = self.catalog.lock().await.revoke_access_key(key_id)?;
        if revoked {
            self.revoked_key_ids
                .write()
                .await
                .insert(key_id.trim().to_string());
        }
        Ok(revoked)
    }

    pub async fn refresh_cached_catalog(&self) -> Result<SignedCatalogManifest, CatalogError> {
        let catalog = self.catalog.lock().await;
        let manifest = catalog.export_signed_manifest(&self.signer)?;
        *self.cached_catalog.write().await = manifest.clone();
        Ok(manifest)
    }

    pub fn verify_api_key(&self, presented: Option<&str>) -> bool {
        let Some(key) = presented else { return false };
        let hashed = sha256_hex(key);
        self.config
            .api_key_sha256_hashes
            .iter()
            .fold(false, |acc, expected| {
                acc | bool::from(expected.as_bytes().ct_eq(hashed.as_bytes()))
            })
    }

    pub fn verify_admin_key(&self, presented: Option<&str>) -> bool {
        match &self.config.admin_key_sha256 {
            Some(expected) => {
                let Some(key) = presented else { return false };
                let hashed = sha256_hex(key);
                bool::from(expected.as_bytes().ct_eq(hashed.as_bytes()))
            }
            None => self.verify_api_key(presented),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::verify_signed_catalog;
    use digitalterrakey_domain::{BasinRegistrationRequest, DTK_STREAM_TOKEN_PREFIX, WaterBodyKind};
    use std::net::IpAddr;

    #[tokio::test]
    async fn stateless_token_verification_and_revocation_in_ram() {
        let state = AppState::new(AppConfig::in_memory_for_test()).unwrap();
        let req = BasinRegistrationRequest {
            basin_id: "lake:chapala-live".into(),
            display_name: "Chapala Telemetry Lake".into(),
            kind: WaterBodyKind::Lake,
            expected_hz: 2.0,
            approx_city: Some("Guadalajara".into()),
            approx_country: Some("MX".into()),
            approx_lat: Some(20.3),
            approx_lon: Some(-103.0),
        };

        let reg = state
            .register_basin_and_mint_token(req, "hydro-client")
            .await
            .expect("register basin and mint token");
        assert!(reg.stream_token.starts_with(DTK_STREAM_TOKEN_PREFIX));
        assert_eq!(reg.beacon_pubkey_hex, state.signer.public_key_hex());

        // cached_catalog was refreshed and signed with the new basin
        {
            let manifest = state.cached_catalog.read().await.clone();
            verify_signed_catalog(&manifest, &state.signer.public_key_hex()).unwrap();
            assert!(manifest
                .payload
                .basins
                .iter()
                .any(|b| b.basin_id == "lake:chapala-live"));
        }

        // Verify with Bearer prefix and raw token
        let now = current_unix_sec();
        let (prefix_bearer, claims_bearer) = state
            .verify_stateless_stream_token(
                &format!("Bearer {}", reg.stream_token),
                Some("mcp:push"),
                now,
            )
            .await
            .unwrap_or_else(|e| panic!("verify Bearer token failed: {} {}", e.code, e.message));
        assert_eq!(prefix_bearer, DTK_STREAM_TOKEN_PREFIX);
        assert_eq!(claims_bearer.key_id, reg.key_id);
        assert_eq!(claims_bearer.basin_id.as_deref(), Some("lake:chapala-live"));

        let (prefix_raw, _) = state
            .verify_stateless_stream_token(&reg.stream_token, None, now)
            .await
            .unwrap_or_else(|e| panic!("verify raw token failed: {} {}", e.code, e.message));
        assert_eq!(prefix_raw, DTK_STREAM_TOKEN_PREFIX);

        // Missing scope fails with FORBIDDEN
        let bad_scope = state
            .verify_stateless_stream_token(&reg.stream_token, Some("admin:root"), now)
            .await
            .expect_err("missing scope must fail");
        assert_eq!(bad_scope.status, StatusCode::FORBIDDEN);
        assert_eq!(bad_scope.code, "INSUFFICIENT_SCOPE");

        // Expired token fails with UNAUTHORIZED TOKEN_EXPIRED
        let exp_claims = StatelessTokenClaims {
            key_id: "bsn-exp-1".into(),
            client_name: "exp-client".into(),
            basin_id: Some("lake:chapala-live".into()),
            scopes: vec!["*".into()],
            issued_at_sec: now - 100,
            expires_at_sec: Some(now - 1),
        };
        let exp_token = state
            .signer
            .mint_stateless_token(DTK_STREAM_TOKEN_PREFIX, &exp_claims)
            .unwrap();
        let expired_err = state
            .verify_stateless_stream_token(&exp_token, Some("mcp:push"), now)
            .await
            .expect_err("expired token must fail");
        assert_eq!(expired_err.status, StatusCode::UNAUTHORIZED);
        assert_eq!(expired_err.code, "TOKEN_EXPIRED");

        // Wildcard scope "*" satisfies any required_scope when valid
        let wild_claims = StatelessTokenClaims {
            expires_at_sec: Some(now + 60),
            key_id: "bsn-wild-1".into(),
            ..exp_claims
        };
        let wild_token = state
            .signer
            .mint_stateless_token(DTK_STREAM_TOKEN_PREFIX, &wild_claims)
            .unwrap();
        assert!(state
            .verify_stateless_stream_token(&wild_token, Some("admin:root"), now)
            .await
            .is_ok());

        // Revoking rejects subsequent verification immediately in RAM
        assert!(state.revoke_access_key(&reg.key_id).await.unwrap());
        let after_revoke = state
            .verify_stateless_stream_token(&reg.stream_token, Some("mcp:push"), now)
            .await
            .expect_err("revoked token must fail");
        assert_eq!(after_revoke.status, StatusCode::UNAUTHORIZED);
        assert_eq!(after_revoke.code, "TOKEN_REVOKED");
    }

    #[test]
    fn app_config_parses_mmdb_trusted_proxies_and_cors_origins() {
        let cfg = AppConfig::from_lookup(|k| match k {
            "DIGITALTERRAKEY_MMDB_PATH" => Some(" /var/lib/dtk/GeoLite2-City.mmdb ".into()),
            "DIGITALTERRAKEY_TRUSTED_PROXIES" => Some("10.0.0.1, 127.0.0.1 , ::1".into()),
            "DIGITALTERRAKEY_CORS_ORIGINS" => {
                Some("https://digitalterrakey.com, http://localhost:5173 ".into())
            }
            _ => None,
        })
        .unwrap();

        assert_eq!(
            cfg.mmdb_path.as_deref(),
            Some("/var/lib/dtk/GeoLite2-City.mmdb")
        );
        assert_eq!(
            cfg.trusted_proxies,
            vec![
                "10.0.0.1".parse::<IpAddr>().unwrap(),
                "127.0.0.1".parse::<IpAddr>().unwrap(),
                "::1".parse::<IpAddr>().unwrap(),
            ]
        );
        assert_eq!(
            cfg.cors_origins,
            vec![
                "https://digitalterrakey.com".to_string(),
                "http://localhost:5173".to_string(),
            ]
        );

        let dbg = format!("{cfg:?}");
        assert!(!dbg.contains("10.0.0.1"));
        assert!(!dbg.contains("127.0.0.1"));

        // Invalid trusted proxy IP must fail closed
        let bad_proxy = AppConfig::from_lookup(|k| match k {
            "DIGITALTERRAKEY_TRUSTED_PROXIES" => Some("10.0.0.1, not-an-ip".into()),
            _ => None,
        });
        assert!(bad_proxy.is_err());
    }

    #[tokio::test]
    async fn register_basin_and_mint_token_validates_quantizes_and_keeps_cache_consistent() {
        let state = AppState::new(AppConfig::in_memory_for_test()).unwrap();

        let invalid_cases = [
            BasinRegistrationRequest {
                basin_id: "   ".into(),
                display_name: "Valid".into(),
                kind: WaterBodyKind::Lake,
                expected_hz: 1.0,
                approx_city: None,
                approx_country: None,
                approx_lat: None,
                approx_lon: None,
            },
            BasinRegistrationRequest {
                basin_id: "lake:bad-name".into(),
                display_name: "   ".into(),
                kind: WaterBodyKind::Lake,
                expected_hz: 1.0,
                approx_city: None,
                approx_country: None,
                approx_lat: None,
                approx_lon: None,
            },
            BasinRegistrationRequest {
                basin_id: "lake:bad-hz".into(),
                display_name: "Bad Hz".into(),
                kind: WaterBodyKind::Lake,
                expected_hz: f64::NAN,
                approx_city: None,
                approx_country: None,
                approx_lat: None,
                approx_lon: None,
            },
            BasinRegistrationRequest {
                basin_id: "lake:bad-lat".into(),
                display_name: "Bad Lat".into(),
                kind: WaterBodyKind::Lake,
                expected_hz: 1.0,
                approx_city: None,
                approx_country: None,
                approx_lat: Some(90.5),
                approx_lon: Some(0.0),
            },
            BasinRegistrationRequest {
                basin_id: "lake:bad-lon".into(),
                display_name: "Bad Lon".into(),
                kind: WaterBodyKind::Lake,
                expected_hz: 1.0,
                approx_city: None,
                approx_country: None,
                approx_lat: Some(20.0),
                approx_lon: Some(f64::INFINITY),
            },
        ];
        for bad_req in invalid_cases {
            let err = state
                .register_basin_and_mint_token(bad_req, "client-a")
                .await
                .unwrap_err();
            assert!(
                matches!(err, CatalogError::InvalidInput(_)),
                "expected InvalidInput, got {err:?}"
            );
        }

        let reg = state
            .register_basin_and_mint_token(
                BasinRegistrationRequest {
                    basin_id: "lake:guadalajara".into(),
                    display_name: "Guadalajara Basin".into(),
                    kind: WaterBodyKind::Lake,
                    expected_hz: 2.0,
                    approx_city: Some("Guadalajara".into()),
                    approx_country: Some("MX".into()),
                    approx_lat: Some(20.6789),
                    approx_lon: Some(-103.3496),
                },
                "client-a",
            )
            .await
            .unwrap();

        assert!((reg.basin.approx_lat.unwrap() - 20.7).abs() < 1e-9);
        assert!((reg.basin.approx_lon.unwrap() - (-103.3)).abs() < 1e-9);

        let zero_reg = state
            .register_basin_and_mint_token(
                BasinRegistrationRequest {
                    basin_id: "river:equator".into(),
                    display_name: "Equator River".into(),
                    kind: WaterBodyKind::River,
                    expected_hz: 1.0,
                    approx_city: None,
                    approx_country: None,
                    approx_lat: Some(-0.04),
                    approx_lon: Some(-0.04),
                },
                "client-b",
            )
            .await
            .unwrap();
        assert_eq!(zero_reg.basin.approx_lat, Some(0.0));
        assert!(!zero_reg.basin.approx_lat.unwrap().is_sign_negative());
        assert_eq!(zero_reg.basin.approx_lon, Some(0.0));
        assert!(!zero_reg.basin.approx_lon.unwrap().is_sign_negative());

        // Concurrent registrations must never let cached_catalog drift from SQLite catalog
        let mut handles = Vec::new();
        for i in 0..16_u32 {
            let st = state.clone();
            handles.push(tokio::spawn(async move {
                st.register_basin_and_mint_token(
                    BasinRegistrationRequest {
                        basin_id: format!("river:concurrent-{i}"),
                        display_name: format!("Concurrent River {i}"),
                        kind: WaterBodyKind::River,
                        expected_hz: 1.0,
                        approx_city: None,
                        approx_country: Some("MX".into()),
                        approx_lat: Some(20.6789),
                        approx_lon: Some(-103.3496),
                    },
                    "concurrent-client",
                )
                .await
                .unwrap();
            }));
        }
        for h in handles {
            h.await.unwrap();
        }

        let cached_manifest = state.cached_catalog.read().await.clone();
        verify_signed_catalog(&cached_manifest, &state.signer.public_key_hex()).unwrap();
        let db_basins = state.catalog.lock().await.list_basins().unwrap();
        assert_eq!(cached_manifest.payload.basins, db_basins);
        let gdl = db_basins
            .iter()
            .find(|b| b.basin_id == "lake:guadalajara")
            .unwrap();
        assert!((gdl.approx_lat.unwrap() - 20.7).abs() < 1e-9);
        assert!((gdl.approx_lon.unwrap() - (-103.3)).abs() < 1e-9);
    }
}
