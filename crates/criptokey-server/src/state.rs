use crate::storage::PublicStore;
use criptokey_crypto::{architect_v1_spec_sha256_hex, BeaconSigner};
use criptokey_domain::{
    ArchitectVersionManifest, SecurityTier, SpatialPointZoom, StreamTickMessage, TwoCharFragment,
    ARCHITECT_VERSION,
};
use criptokey_ingestors::{
    seed_default_buoys, seed_default_lighthouses, FaceCheckVerifier, IngestMessage,
};
use criptokey_wave::WaveEngine;
use rand_core::{OsRng, RngCore};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use subtle::ConstantTimeEq;
use tokio::sync::{broadcast, mpsc, Mutex};
use zeroize::{Zeroize, ZeroizeOnDrop};

pub type ForgePick = TwoCharFragment;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub bind_addr: String,
    pub db_path: String,
    pub beacon_seed: [u8; 32],
    pub api_key_sha256_hashes: HashSet<String>,
    pub allow_anonymous_derive: bool,
    pub facecheck_secrets: HashMap<String, String>,
    pub enable_live_ingestors: bool,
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
            beacon_seed: [77u8; 32],
            api_key_sha256_hashes: keys,
            allow_anonymous_derive: false,
            facecheck_secrets: fc,
            enable_live_ingestors: false,
        }
    }

    pub fn from_env() -> Self {
        let bind_addr = std::env::var("CRIPTOKEY_BIND").unwrap_or_else(|_| "0.0.0.0:8080".into());
        let db_path =
            std::env::var("CRIPTOKEY_DB_PATH").unwrap_or_else(|_| "criptokey_public.db".into());
        let mut beacon_seed = [0u8; 32];
        if let Ok(hex_seed) = std::env::var("CRIPTOKEY_BEACON_SEED_HEX") {
            if let Ok(bytes) = hex::decode(hex_seed) {
                if bytes.len() == 32 {
                    beacon_seed.copy_from_slice(&bytes);
                }
            }
        }
        if beacon_seed == [0u8; 32] {
            OsRng.fill_bytes(&mut beacon_seed);
        }
        let api_key_sha256_hashes = std::env::var("CRIPTOKEY_API_KEYS")
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| {
                if s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()) {
                    s.to_lowercase()
                } else {
                    sha256_hex(s)
                }
            })
            .collect();
        let allow_anonymous_derive = std::env::var("CRIPTOKEY_ALLOW_ANONYMOUS_DERIVE")
            .map(|v| v == "true" || v == "1")
            .unwrap_or(false);
        let mut facecheck_secrets = HashMap::new();
        if let Ok(raw) = std::env::var("CRIPTOKEY_FACECHECK_SECRETS") {
            for pair in raw.split(',') {
                if let Some((k, v)) = pair.split_once(':') {
                    facecheck_secrets.insert(k.trim().to_string(), v.trim().to_string());
                }
            }
        }
        let enable_live_ingestors = std::env::var("CRIPTOKEY_ENABLE_LIVE_INGESTORS")
            .map(|v| v != "false" && v != "0")
            .unwrap_or(true);
        Self {
            bind_addr,
            db_path,
            beacon_seed,
            api_key_sha256_hashes,
            allow_anonymous_derive,
            facecheck_secrets,
            enable_live_ingestors,
        }
    }
}

pub fn sha256_hex(input: &str) -> String {
    let mut h = Sha256::new();
    h.update(input.as_bytes());
    hex::encode(h.finalize())
}

#[derive(Zeroize, ZeroizeOnDrop)]
pub struct ForgeSession {
    pub session_token: String,
    pub expires_at_sec: i64,
    #[zeroize(skip)]
    pub picks: Vec<TwoCharFragment>,
    #[zeroize(skip)]
    pub max_tier: SecurityTier,
    #[zeroize(skip)]
    pub last_point: Option<SpatialPointZoom>,
    pub client_commitments: Vec<[u8; 32]>,
}

pub struct AppState {
    pub config: AppConfig,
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
    pub fn new(config: AppConfig) -> rusqlite::Result<Arc<Self>> {
        let store = PublicStore::open(&config.db_path)?;
        store.upsert_architect_version(&ArchitectVersionManifest {
            version: ARCHITECT_VERSION.to_string(),
            spec_sha256: architect_v1_spec_sha256_hex(),
            published_at_ms: 1_796_558_400_000,
            notes: "Initial CRIPTOKEY Core Architect release: buoys, 1Hz digital tide wave, FaceCheck bio-heartbeats, zoom security tiers.".into(),
        })?;

        let buoys = seed_default_buoys();
        let wave = WaveEngine::new(buoys);
        for b in wave.buoy_states() {
            store.upsert_buoy(&b)?;
        }
        for lh in seed_default_lighthouses() {
            store.upsert_lighthouse(&lh)?;
        }

        let mut initial_hash = [0u8; 32];
        let mut initial_tick = 0_i64;
        if let Some(latest) = store.get_latest_pulse()? {
            if let Ok(bytes) = hex::decode(&latest.pulse_hash) {
                if bytes.len() == 32 {
                    initial_hash.copy_from_slice(&bytes);
                    initial_tick = latest.tick_unix_sec;
                }
            }
        }

        let (ingest_tx, ingest_rx) = mpsc::channel(4096);
        let (stream_tx, _) = broadcast::channel(64);
        let signer = BeaconSigner::from_seed(config.beacon_seed);
        let facecheck = FaceCheckVerifier::new(config.facecheck_secrets.clone());

        Ok(Arc::new(Self {
            config,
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

    pub fn verify_api_key(&self, presented: Option<&str>) -> bool {
        if self.config.allow_anonymous_derive {
            return true;
        }
        let Some(key) = presented else { return false };
        let hashed = sha256_hex(key);
        self.config
            .api_key_sha256_hashes
            .iter()
            .fold(false, |acc, expected| {
                acc | bool::from(expected.as_bytes().ct_eq(hashed.as_bytes()))
            })
    }
}
