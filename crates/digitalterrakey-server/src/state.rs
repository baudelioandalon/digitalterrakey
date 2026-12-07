use crate::catalog::{CatalogError, DtkCatalogStore};
use crate::ring_stream::InMemoryRingSink;
use crate::storage::PublicStore;
use digitalterrakey_crypto::{architect_v1_spec_sha256_hex, BeaconSigner};
use digitalterrakey_domain::{
    ArchitectVersionManifest, SecurityTier, SignedCatalogManifest, SpatialPointZoom,
    StreamTickMessage, TwoCharFragment, ARCHITECT_VERSION, DEFAULT_WORLD_ID,
};
use digitalterrakey_ingestors::{seed_default_lighthouses, FaceCheckVerifier, IngestMessage};
use digitalterrakey_wave::WaveEngine;
use rand_core::{OsRng, RngCore};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use subtle::ConstantTimeEq;
use tokio::sync::{broadcast, mpsc, Mutex, RwLock};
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
    pub stream_tx: broadcast::Sender<StreamTickMessage>,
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

        let (ingest_tx, ingest_rx) = mpsc::channel(4096);
        let (stream_tx, _) = broadcast::channel(64);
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
            ingest_tx,
            ingest_rx: Mutex::new(Some(ingest_rx)),
            stream_tx,
            facecheck: Mutex::new(facecheck),
            forge_sessions: Mutex::new(HashMap::new()),
        }))
    }

    pub async fn refresh_cached_catalog(&self) -> Result<SignedCatalogManifest, CatalogError> {
        let manifest = self
            .catalog
            .lock()
            .await
            .export_signed_manifest(&self.signer)?;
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
