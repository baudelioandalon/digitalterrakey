# DigitalTerraKey Core Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build **DigitalTerraKey Core (`ARCHITECT:v1.0.0`)** — a Rust cyber-physical web backend (`axum` + `tokio` + SQLite WAL + OpenAPI 3.1 + 1 Hz WebSocket) and WASM-compilable cryptographic/spatial engine combining real physical buoy/weather stations (*Las Boyas*), coastal/port drop-off gateways for maritime AIS & customs feeds (*Los Faros y Barcos*), live internet news/media streams (*La Marea Digital*, max 2 chars/hash), and pseudonymized FaceCheck bio-pulses (*Los Peces*) to issue verifiable signed public pulses and zoom-scaled private cryptographic keys.

**Architecture:** A 5-crate Cargo workspace with strict separation between pure, I/O-free logic compilable to both native and `wasm32-unknown-unknown` (`digitalterrakey-domain`, `digitalterrakey-crypto`, `digitalterrakey-wave`) and async I/O runtime layers (`digitalterrakey-ingestors`, `digitalterrakey-server`). Every protocol artifact binds `ARCHITECT:v1.0.0` and `spec_sha256`; secret material uses `ZeroizeOnDrop` with strict zero retention in SQLite and logs.

**Tech Stack:** Rust (edition 2021, stable toolchain + `wasm32-unknown-unknown` target), `blake3`, `sha3`, `sha2`, `hmac`, `hkdf`, `argon2`, `ed25519-dalek`, `x25519-dalek`, `k256`, `bip39`, `zeroize`, `subtle`, `tokio`, `axum 0.8`, `utoipa 5`, `reqwest 0.12`, `rusqlite 0.32` (bundled), `wiremock 0.6`.

**Spec:** `/Users/baudelio/Documents/ChatGPT/DigitalTerraKey/docs/superpowers/specs/2026-12-06-digitalterrakey-core-design.md`

## Global Constraints

- **Architect Version:** `ARCHITECT:v1.0.0` with canonical manifest at `docs/architect/v1.0.0.md` embedded via `include_bytes!` in `digitalterrakey-domain`.
- **Domain Separation Prefix:** Every hash/KDF domain starts with `DIGITALTERRAKEY:ARCH:v1:<DOMAIN>`.
- **Two-Character Extraction Rule:** First decimal digit (`'0'..='9'`) + first hex letter (`'a'..='f'`) of lowercase `SHA3-256` hex digest, with deterministic fallbacks `digest[0] % 10` and `b"abcdef"[digest[1] % 6]`. Never use raw fragments directly as key bits.
- **Zoom-to-Security Tiers:** `z ∈ [0.0, 6.999]` → `T1_ORBIT` (16 B / 128-bit); `z ∈ [7.0, 13.999]` → `T2_COASTAL` (32 B / 256-bit); `z ∈ [14.0, 19.999]` → `T3_REEF` (48 B / 384-bit + Argon2id `16 MiB, t=2, p=1`); `z ∈ [20.0, 30.0]` → `T4_FACE_TO_FACE` (64 B / 512-bit + Argon2id `64 MiB, t=3, p=1`).
- **WASM Compatibility Gate:** `digitalterrakey-domain`, `digitalterrakey-crypto`, and `digitalterrakey-wave` MUST compile cleanly with `cargo check --target wasm32-unknown-unknown`.
- **Zero Retention:** SQLite stores ONLY 14 public/pseudonymized tables (`architect_versions`, `buoys`, `geographic_accounts`, `public_pulses`, `reefs`, `opportunity_signals`, `lighthouses`, `vessel_arrivals`, `bio_snapshot_receipts`, `fish_registry`, `fish_consumptions`, `kraken_alerts`, `ping_currents`, `api_keys`). Private seeds, derived keys, `ClientEntropy`, forge picks, confidential customs PII, real FaceCheck user IDs/biometrics, raw issued API keys, and user coordinates MUST NEVER touch SQLite or logs; secret buffers MUST implement `ZeroizeOnDrop`.
- **FaceCheck Privacy:** `FaceCheckPulse` uses `#[serde(deny_unknown_fields)]`, validates `fish_id` is 64 lowercase hex chars (pre-HMACed by FaceCheck), enforces `HMAC-SHA256` (`401`) and ±60 s anti-replay window (`409`).
- **Fail-Closed Entropy:** When `EntropyHealth == Halted`, `/v1/keys/derive` and `/v1/forge/{id}/finalize` MUST return `503 Service Unavailable` (`ENTROPY_HALTED`).
- **Git Discipline:** Stage explicit file paths with `git add -- <paths>`, never `git add -A` or `git add .`. Commit messages must be concise, imperative, and technical.

---

## File Structure

```text
DigitalTerraKey/
├── .gitignore
├── Cargo.toml                                        # Cargo workspace manifest & shared dependency versions
├── docs/
│   ├── superpowers/specs/2026-12-06-digitalterrakey-core-design.md
│   ├── superpowers/plans/2026-12-06-digitalterrakey-core.md
│   └── architect/v1.0.0.md                           # Immutable canonical Architect Version v1.0.0 manifest
└── crates/
    ├── digitalterrakey-domain/
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs                                # Re-exports & ARCHITECT_VERSION constant
    │       ├── architect.rs                          # ArchitectVersionManifest & embedded v1.0.0 bytes
    │       ├── entropy.rs                            # SecurityTier, TwoCharFragment, EntropyHealth, KeyFormat, DerivedKeyEnvelope
    │       ├── spatial.rs                            # SpatialPointZoom, BuoyOrigin, BuoyTelemetry, BuoyTickState, WaveFront
    │       ├── tide.rs                               # TideEvent, FaceCheckPulse, FaceCheckEventKind, CoarseRegion, GeographicAccountEvent
    │       ├── maritime.rs                           # Lighthouse, MaritimeDropKind, VesselDockPayload, LighthouseDropEvent
    │       ├── threat.rs                             # KrakenKind, AlertSeverity, HoneypotEventInput, SimulateKrakenInput, KrakenAlert
    │       ├── beacon.rs                             # PublicPulse, MerkleProofStep, MerkleInclusionProof, StreamTickMessage
    │       ├── reef.rs                               # WaterType, EcosystemKind, PresenceState, ReefEcosystem, OpportunitySignal
    │       └── error.rs                              # DomainError, ApiErrorBody
    ├── digitalterrakey-crypto/
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs                                # Re-exports & error type CryptoError
    │       ├── fragment.rs                           # extract_two_char, compute_spec_sha256, domain hashers (BuoyRoot, Tide, Bio)
    │       ├── merkle.rs                             # BuoyMerkleTree (BLAKE3), MerkleInclusionProof generation & verification
    │       ├── beacon.rs                             # canonical_pulse_bytes, BeaconSigner (Ed25519), verify_public_pulse
    │       ├── hd.rs                                 # BIP-32 (secp256k1) and SLIP-0010 (Ed25519) HD derivation
    │       ├── kdf.rs                                # SecretBytes (ZeroizeOnDrop), compute_client_entropy, derive_key_material (T1..T4)
    │       └── tests/statistical.rs                  # 10,000-sample statistical randomness & avalanche test suite
    ├── digitalterrakey-wave/
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs                                # Re-exports
    │       ├── geo.rs                                # encode_quadkey (z=0..=30 -> u64), haversine_km
    │       └── engine.rs                             # WaveEngine (1 Hz tick, expanding WaveFronts, 60s ring buffer, EntropyHealth, sample_field)
    ├── digitalterrakey-ingestors/
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs                                # IngestMessage enum, seed_default_buoys, start_ingestors
    │       ├── circuit.rs                            # CircuitBreaker (Closed/Open/HalfOpen) & backoff helper
    │       ├── buoys.rs                              # NOAA NDBC/BuoyCAM, NOAA CO-OPS, Open-Meteo, USGS parsers & async pollers
    │       ├── tide.rs                               # GDELT, Wikimedia EventStreams SSE, RSS/Atom parsers & async workers
    │       ├── maritime.rs                           # Default UN/LOCODE Lighthouses & Digitraffic Marine AIS open connector
    │       └── facecheck.rs                          # FaceCheckVerifier (HMAC-SHA256, ±60s anti-replay, strict 64-hex fish_id)
    └── digitalterrakey-server/
        ├── Cargo.toml
        └── src/
            ├── lib.rs                                # build_router(state), AppConfig
            ├── main.rs                               # Binary entrypoint, env config, tracing setup, server start
            ├── storage.rs                            # PublicStore (SQLite WAL, 6 public tables, migrations)
            ├── state.rs                              # AppState, ForgeSessionStore (TTL 120s, ZeroizeOnDrop), ApiKeyStore, RateLimiter
            ├── ticker.rs                             # 1 Hz tick orchestrator (ingestors -> WaveEngine -> sign -> SQLite -> broadcast)
            ├── routes/
            │   ├── mod.rs                            # Router assembly & OpenAPI 3.1 doc (`ApiDoc`)
            │   ├── public.rs                         # /.well-known/digitalterrakey.json, /v1/architect/versions, /v1/health, /v1/buoys, /v1/beacon/*, /v1/reefs
            │   ├── stream.rs                         # WS /v1/stream (1 Hz broadcast)
            │   ├── forge.rs                          # POST /v1/forge/session, /v1/forge/{id}/pick, /v1/forge/{id}/finalize
            │   ├── keys.rs                           # POST /v1/keys/derive (API key auth, fail-closed 503)
            │   ├── lighthouses.rs                    # GET /v1/lighthouses, POST /v1/lighthouses/{id}/dock, GET .../arrivals
            │   ├── threats.rs                        # POST /v1/threat/honeypot, POST /v1/threat/kraken/simulate, GET /v1/threat/alerts
            │   ├── insights.rs                       # GET /v1/ping/currents, GET /v1/insights/heatmap, GET /v1/insights/top-places, POST /v1/data/api-keys
            │   └── ingest.rs                         # POST /v1/accounts/events, POST /v1/ingest/facecheck/pulse
            └── tests/
                ├── api_integration.rs                # E2E REST + WS 1 Hz + Ed25519 + Merkle proof + Forge + Fail-Closed 503
                └── zero_retention_audit.rs           # Sentinel-based SQLite & log zero-retention audit
```

---

### Task 1: Toolchain Verification, Workspace Scaffold, Architect v1.0.0 Manifest & `digitalterrakey-domain`

**Files:**
- Create: `.gitignore`
- Create: `Cargo.toml`
- Create: `docs/architect/v1.0.0.md`
- Create: `crates/digitalterrakey-domain/Cargo.toml`
- Create: `crates/digitalterrakey-domain/src/lib.rs`
- Create: `crates/digitalterrakey-domain/src/architect.rs`
- Create: `crates/digitalterrakey-domain/src/entropy.rs`
- Create: `crates/digitalterrakey-domain/src/spatial.rs`
- Create: `crates/digitalterrakey-domain/src/tide.rs`
- Create: `crates/digitalterrakey-domain/src/maritime.rs`
- Create: `crates/digitalterrakey-domain/src/threat.rs`
- Create: `crates/digitalterrakey-domain/src/beacon.rs`
- Create: `crates/digitalterrakey-domain/src/reef.rs`
- Create: `crates/digitalterrakey-domain/src/error.rs`

**Interfaces:**
- Consumes: `docs/superpowers/specs/2026-12-06-digitalterrakey-core-design.md`
- Produces:
  - `digitalterrakey_domain::ARCHITECT_VERSION: &str` (`"ARCHITECT:v1.0.0"`)
  - `digitalterrakey_domain::ARCHITECT_V1_MANIFEST_BYTES: &[u8]`
  - `digitalterrakey_domain::SecurityTier::from_zoom(zoom: f64) -> Result<SecurityTier, DomainError>` with `.output_len_bytes() -> usize`, `.tier_id() -> &'static str`, `.min_tide_fragments() -> usize`
  - `digitalterrakey_domain::SpatialPointZoom::new(lat: f64, lon: f64, zoom: f64) -> Result<Self, DomainError>`
  - `digitalterrakey_domain::TwoCharFragment::new(digit: char, alpha: char) -> Result<Self, DomainError>` with `.as_str() -> &str`, `.canonical_index() -> u8`
  - All shared DTOs: `ArchitectVersionManifest`, `BuoyOrigin`, `BuoySourceKind`, `BuoyTelemetry`, `BuoyTickState`, `TideEvent`, `TideSourceKind`, `FaceCheckPulse`, `FaceCheckEventKind`, `CoarseRegion`, `GeographicAccountEvent`, `Lighthouse`, `MaritimeDropKind`, `VesselDockPayload`, `LighthouseDropEvent`, `WaveFront`, `PublicPulse`, `MerkleProofStep`, `MerkleInclusionProof`, `StreamTickMessage`, `KeyFormat`, `DerivedKeyEnvelope`, `EntropyHealth`, `WaterType`, `EcosystemKind`, `PresenceState`, `ReefEcosystem`, `OpportunitySignal`, `DomainError`, `ApiErrorBody`.

- [ ] **Step 1: Ensure Rust stable toolchain and `wasm32-unknown-unknown` target are installed**

Run:
```bash
export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:$PATH"
if ! command -v rustc >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
  export PATH="$HOME/.cargo/bin:$PATH"
fi
rustup target add wasm32-unknown-unknown
rustc --version && cargo --version
```
Expected: `rustc 1.xx.x` and `cargo 1.xx.x` printed, and `wasm32-unknown-unknown` installed.

- [ ] **Step 2: Create `.gitignore`, root `Cargo.toml`, and `docs/architect/v1.0.0.md`**

Create `.gitignore`:
```gitignore
/target
**/*.rs.bk
*.db
*.db-wal
*.db-shm
.env
```

Create `Cargo.toml`:
```toml
[workspace]
resolver = "2"
members = [
    "crates/digitalterrakey-domain",
]

[workspace.package]
version = "1.0.0"
edition = "2021"
license = "Apache-2.0"

[workspace.dependencies]
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
thiserror = "2.0"
hex = "0.4"
base64 = "0.22"
blake3 = "1.5"
sha3 = "0.10"
sha2 = "0.10"
hmac = "0.12"
hkdf = "0.12"
argon2 = "0.5"
ed25519-dalek = { version = "2.1", features = ["rand_core", "zeroize"] }
x25519-dalek = { version = "2.0", features = ["static_secrets", "zeroize"] }
k256 = { version = "0.13", features = ["ecdsa", "arithmetic"] }
bip39 = "2.1"
zeroize = { version = "1.8", features = ["derive"] }
rand_core = { version = "0.6", features = ["getrandom"] }
getrandom = { version = "0.2", features = ["js"] }
subtle = "2.6"
utoipa = { version = "5.3", features = ["axum_extras"] }
tokio = { version = "1.43", features = ["full"] }
axum = { version = "0.8", features = ["ws", "macros"] }
tower-http = { version = "0.6", features = ["cors", "trace"] }
reqwest = { version = "0.12", default-features = false, features = ["json", "rustls-tls", "stream"] }
rusqlite = { version = "0.32", features = ["bundled"] }
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "json"] }
uuid = { version = "1.11", features = ["v4", "serde"] }
wiremock = "0.6"
```

Create `docs/architect/v1.0.0.md`:
```markdown
# DigitalTerraKey Architect Manifest — ARCHITECT:v1.0.0

- Version: ARCHITECT:v1.0.0
- Protocol Binary Version: 1
- Domain Prefix: DIGITALTERRAKEY:ARCH:v1
- Fragment Rule: first ASCII decimal digit ('0'..'9') + first ASCII hex letter ('a'..'f') of SHA3-256 hex digest
- Fallback Digit: digest[0] % 10
- Fallback Alpha: b"abcdef"[digest[1] % 6]
- Zoom Security Tiers:
  - T1_ORBIT: zoom [0.0, 6.999], 128-bit (16 bytes), BLAKE3-128 + HKDF-SHA3-256
  - T2_COASTAL: zoom [7.0, 13.999], 256-bit (32 bytes), BLAKE3-256 + SHA3-256 + HKDF-SHA3-256
  - T3_REEF: zoom [14.0, 19.999], 384-bit (48 bytes), SHA3-384 + BLAKE3-384 XOF + Argon2id(16MiB,t=2,p=1)
  - T4_FACE_TO_FACE: zoom [20.0, 30.0], 512-bit (64 bytes), SHA3-512 + BLAKE3-512 XOF + Argon2id(64MiB,t=3,p=1)
- Quadkey Precision: Morton u64 up to zoom 30 (60 bits)
- Wave Cadence: 1 Hz UTC, Haversine speed 1500 km/s, wave lifetime 12 s
- Public Pulse Chain: Canonical binary v1 + SHA3-256 + Ed25519 signature + BLAKE3 Buoy Merkle Root
- Key Formats: raw_seed, bip39, ed25519 (SLIP-0010), secp256k1 (BIP-32), x25519, symmetric_aead
- Maritime & Customs Gateways: Lighthouses anchored by UN/LOCODE ports; MARITIME_DROP domain hashing (max 2 chars) without storing confidential commercial PII.
- Privacy Policy: Zero retention of private keys, seeds, client cursor entropy, or PII; FaceCheck fish_id pre-HMACed 64-char hex only.
```

- [ ] **Step 3: Create `crates/digitalterrakey-domain/Cargo.toml` and write failing unit tests first**

Create `crates/digitalterrakey-domain/Cargo.toml`:
```toml
[package]
name = "digitalterrakey-domain"
version.workspace = true
edition.workspace = true

[dependencies]
serde.workspace = true
serde_json.workspace = true
thiserror.workspace = true
utoipa = { workspace = true, optional = true }

[features]
default = ["openapi"]
openapi = ["dep:utoipa"]
```

Create `crates/digitalterrakey-domain/src/lib.rs` with failing unit tests at the bottom (modules initially stubbed/unimplemented):
```rust
pub mod architect;
pub mod beacon;
pub mod entropy;
pub mod error;
pub mod maritime;
pub mod reef;
pub mod spatial;
pub mod threat;
pub mod tide;

pub use architect::*;
pub use beacon::*;
pub use entropy::*;
pub use error::*;
pub use maritime::*;
pub use reef::*;
pub use spatial::*;
pub use threat::*;
pub use tide::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn security_tier_maps_zoom_boundaries_accurately() {
        assert_eq!(SecurityTier::from_zoom(0.0).unwrap(), SecurityTier::T1Orbit);
        assert_eq!(SecurityTier::from_zoom(6.999).unwrap(), SecurityTier::T1Orbit);
        assert_eq!(SecurityTier::from_zoom(7.0).unwrap(), SecurityTier::T2Coastal);
        assert_eq!(SecurityTier::from_zoom(13.999).unwrap(), SecurityTier::T2Coastal);
        assert_eq!(SecurityTier::from_zoom(14.0).unwrap(), SecurityTier::T3Reef);
        assert_eq!(SecurityTier::from_zoom(19.999).unwrap(), SecurityTier::T3Reef);
        assert_eq!(SecurityTier::from_zoom(20.0).unwrap(), SecurityTier::T4FaceToFace);
        assert_eq!(SecurityTier::from_zoom(30.0).unwrap(), SecurityTier::T4FaceToFace);
        assert!(SecurityTier::from_zoom(-0.1).is_err());
        assert!(SecurityTier::from_zoom(30.01).is_err());
        assert!(SecurityTier::from_zoom(f64::NAN).is_err());
    }

    #[test]
    fn two_char_fragment_validates_digit_plus_alpha_and_canonical_index() {
        let f0 = TwoCharFragment::new('0', 'a').unwrap();
        assert_eq!(f0.as_str(), "0a");
        assert_eq!(f0.canonical_index(), 0);

        let f59 = TwoCharFragment::new('9', 'f').unwrap();
        assert_eq!(f59.as_str(), "9f");
        assert_eq!(f59.canonical_index(), 59);

        assert!(TwoCharFragment::new('a', '0').is_err());
        assert!(TwoCharFragment::new('5', 'g').is_err());
    }

    #[test]
    fn facecheck_pulse_rejects_unknown_pii_fields() {
        let with_pii = r#"{
            "fish_id": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            "event_kind": "birth",
            "event_hash": "abcdef0123456789",
            "occurred_at_ms": 1733480000000,
            "employee_name": "Jane Doe"
        }"#;
        let parsed: Result<FaceCheckPulse, _> = serde_json::from_str(with_pii);
        assert!(parsed.is_err(), "unknown PII fields must be rejected");
    }

    #[test]
    fn spatial_point_validates_lat_lon_zoom() {
        let p = SpatialPointZoom::new(20.6597, -103.3496, 26.5).unwrap();
        assert_eq!(p.security_tier(), SecurityTier::T4FaceToFace);
        assert!(SpatialPointZoom::new(91.0, 0.0, 5.0).is_err());
        assert!(SpatialPointZoom::new(0.0, -181.0, 5.0).is_err());
    }

    #[test]
    fn architect_manifest_is_embedded_non_empty() {
        assert_eq!(ARCHITECT_VERSION, "ARCHITECT:v1.0.0");
        assert!(ARCHITECT_V1_MANIFEST_BYTES.len() > 200);
    }

    #[test]
    fn fish_winner_precedence_master_always_wins_else_oldest_prevails() {
        // Master younger beats non-master older
        let (w1, l1, r1) = resolve_fish_winner(
            ("a".repeat(64).as_str(), false, 1_000),
            ("b".repeat(64).as_str(), true, 9_000),
        );
        assert_eq!(w1, "b".repeat(64));
        assert_eq!(l1, "a".repeat(64));
        assert_eq!(r1, FishWinReason::MasterPrecedence);

        // Both non-master -> oldest (smallest born_at_ms) wins
        let (w2, l2, r2) = resolve_fish_winner(
            ("a".repeat(64).as_str(), false, 2_000),
            ("b".repeat(64).as_str(), false, 1_500),
        );
        assert_eq!(w2, "b".repeat(64));
        assert_eq!(l2, "a".repeat(64));
        assert_eq!(r2, FishWinReason::AgePrecedence);

        // Both master -> oldest (smallest born_at_ms) wins
        let (w3, _, r3) = resolve_fish_winner(
            ("a".repeat(64).as_str(), true, 1_000),
            ("b".repeat(64).as_str(), true, 5_000),
        );
        assert_eq!(w3, "a".repeat(64));
        assert_eq!(r3, FishWinReason::AgePrecedence);
    }

    #[test]
    fn vessel_dock_payload_rejects_unknown_confidential_customs_fields() {
        let confidential = r#"{
            "vessel_ref": "MMSI-345001234",
            "drop_kind": "customs_clearance",
            "payload_digest_hex": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            "importer_tax_id": "RFC123456789"
        }"#;
        let parsed: Result<VesselDockPayload, _> = serde_json::from_str(confidential);
        assert!(parsed.is_err(), "unknown commercial/customs PII fields must be rejected");
    }
}
```

- [ ] **Step 4: Run `cargo test -p digitalterrakey-domain` to confirm it fails before modules exist**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-domain`
Expected: FAIL with missing module files (`architect.rs`, `entropy.rs`, etc.).

- [ ] **Step 5: Implement all 7 modules in `crates/digitalterrakey-domain/src/`**

Create `crates/digitalterrakey-domain/src/error.rs`:
```rust
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum DomainError {
    #[error("invalid latitude {0}: expected [-90.0, 90.0]")]
    InvalidLatitude(String),
    #[error("invalid longitude {0}: expected [-180.0, 180.0]")]
    InvalidLongitude(String),
    #[error("invalid zoom {0}: expected [0.0, 30.0]")]
    InvalidZoom(String),
    #[error("invalid two-char fragment: expected digit '0'..'9' followed by alpha 'a'..'f'")]
    InvalidFragment,
    #[error("invalid fish_id: expected 64 lowercase hex characters")]
    InvalidFishId,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ApiErrorBody {
    pub error_code: String,
    pub message: String,
    pub architect_version: String,
    pub request_id: String,
}
```

Create `crates/digitalterrakey-domain/src/architect.rs`:
```rust
use serde::{Deserialize, Serialize};

pub const ARCHITECT_VERSION: &str = "ARCHITECT:v1.0.0";
pub const ARCHITECT_DOMAIN_PREFIX: &str = "DIGITALTERRAKEY:ARCH:v1";
pub const PROTOCOL_BINARY_VERSION: u16 = 1;
pub const ARCHITECT_V1_MANIFEST_BYTES: &[u8] = include_bytes!("../../../docs/architect/v1.0.0.md");

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ArchitectVersionManifest {
    pub version: String,
    pub spec_sha256: String,
    pub published_at_ms: i64,
    pub notes: String,
}
```

Create `crates/digitalterrakey-domain/src/entropy.rs`:
```rust
use crate::DomainError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SecurityTier {
    T1Orbit,
    T2Coastal,
    T3Reef,
    T4FaceToFace,
}

impl SecurityTier {
    pub fn from_zoom(zoom: f64) -> Result<Self, DomainError> {
        if !zoom.is_finite() || !(0.0..=30.0).contains(&zoom) {
            return Err(DomainError::InvalidZoom(zoom.to_string()));
        }
        if zoom < 7.0 {
            Ok(Self::T1Orbit)
        } else if zoom < 14.0 {
            Ok(Self::T2Coastal)
        } else if zoom < 20.0 {
            Ok(Self::T3Reef)
        } else {
            Ok(Self::T4FaceToFace)
        }
    }

    pub fn output_len_bytes(self) -> usize {
        match self {
            Self::T1Orbit => 16,
            Self::T2Coastal => 32,
            Self::T3Reef => 48,
            Self::T4FaceToFace => 64,
        }
    }

    pub fn tier_id(self) -> &'static str {
        match self {
            Self::T1Orbit => "T1_ORBIT",
            Self::T2Coastal => "T2_COASTAL",
            Self::T3Reef => "T3_REEF",
            Self::T4FaceToFace => "T4_FACE_TO_FACE",
        }
    }

    pub fn min_tide_fragments(self) -> usize {
        match self {
            Self::T1Orbit => 32,
            Self::T2Coastal | Self::T3Reef | Self::T4FaceToFace => 64,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct TwoCharFragment(String);

impl TwoCharFragment {
    pub fn new(digit: char, alpha: char) -> Result<Self, DomainError> {
        if !digit.is_ascii_digit() || !matches!(alpha, 'a'..='f') {
            return Err(DomainError::InvalidFragment);
        }
        let mut s = String::with_capacity(2);
        s.push(digit);
        s.push(alpha);
        Ok(Self(s))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn canonical_index(&self) -> u8 {
        let bytes = self.0.as_bytes();
        let d = bytes[0] - b'0';
        let a = bytes[1] - b'a';
        d * 6 + a
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum EntropyHealth {
    Healthy,
    Degraded,
    Halted,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum KeyFormat {
    RawSeed,
    Bip39,
    Ed25519,
    Secp256k1,
    X25519,
    SymmetricAead,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct DerivedKeyEnvelope {
    pub architect_version: String,
    pub spec_sha256: String,
    pub security_tier: SecurityTier,
    pub format: KeyFormat,
    pub tick_unix_sec: i64,
    pub health_status: EntropyHealth,
    pub output_bits: usize,
    pub derivation_path: Option<String>,
    pub public_key_hex: Option<String>,
    pub secret_material: String,
    pub secret_base64url: Option<String>,
}
```

Create `crates/digitalterrakey-domain/src/spatial.rs`:
```rust
use crate::{DomainError, SecurityTier, TwoCharFragment};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct SpatialPointZoom {
    pub lat: f64,
    pub lon: f64,
    pub zoom: f64,
}

impl SpatialPointZoom {
    pub fn new(lat: f64, lon: f64, zoom: f64) -> Result<Self, DomainError> {
        if !lat.is_finite() || !(-90.0..=90.0).contains(&lat) {
            return Err(DomainError::InvalidLatitude(lat.to_string()));
        }
        if !lon.is_finite() || !(-180.0..=180.0).contains(&lon) {
            return Err(DomainError::InvalidLongitude(lon.to_string()));
        }
        let _ = SecurityTier::from_zoom(zoom)?;
        Ok(Self { lat, lon, zoom })
    }

    pub fn security_tier(&self) -> SecurityTier {
        SecurityTier::from_zoom(self.zoom).expect("validated zoom")
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum BuoySourceKind {
    NoaaNdbc,
    NoaaBuoyCam,
    NoaaCoOps,
    OpenMeteo,
    UsgsSeismic,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct BuoyOrigin {
    pub buoy_id: String,
    pub name: String,
    pub source_kind: BuoySourceKind,
    pub lat: f64,
    pub lon: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct BuoyTelemetry {
    pub buoy_id: String,
    pub observed_at_ms: i64,
    pub wave_height_m: Option<f64>,
    pub dominant_period_s: Option<f64>,
    pub tide_level_m: Option<f64>,
    pub pressure_hpa: Option<f64>,
    pub wind_speed_mps: Option<f64>,
    pub temperature_c: Option<f64>,
    pub raw_payload_bytes: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct BuoyTickState {
    pub buoy_id: String,
    pub name: String,
    pub source_kind: BuoySourceKind,
    pub lat: f64,
    pub lon: f64,
    pub root_hex: String,
    pub current_fragment: TwoCharFragment,
    pub last_observed_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct WaveFront {
    pub wave_id: String,
    pub origin_buoy_id: String,
    pub origin_lat: f64,
    pub origin_lon: f64,
    pub born_tick_unix_sec: i64,
    pub radius_km: f64,
    pub speed_km_per_sec: f64,
    pub bandwidth_km: f64,
    pub seed_fragment: TwoCharFragment,
}
```

Create `crates/digitalterrakey-domain/src/tide.rs`:
```rust
use crate::{DomainError, TwoCharFragment};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum TideSourceKind {
    Gdelt,
    WikimediaSse,
    RssAtom,
    GeographicAccount,
    PlayerProbe,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct TideEvent {
    pub source_kind: TideSourceKind,
    pub source_id: String,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub fetched_at_ns: u64,
    pub fragment: TwoCharFragment,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum FaceCheckEventKind {
    Birth,
    Heartbeat,
    Consume,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum FishWinReason {
    MasterPrecedence,
    AgePrecedence,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum FishDietWindow {
    Hour,
    Day,
    Week,
    Month,
}

impl FishDietWindow {
    pub fn duration_ms(self) -> i64 {
        match self {
            Self::Hour => 3_600_000,
            Self::Day => 86_400_000,
            Self::Week => 7 * 86_400_000,
            Self::Month => 30 * 86_400_000,
        }
    }
}

/// Resolves which fish absorbs the other when two duplicate enrollments meet:
/// 1) Master enrollment (`is_master = true`) ALWAYS wins even if younger.
/// 2) Otherwise oldest age (smallest `born_at_ms`) prevails.
/// 3) Tie-breaker: lexicographically smaller `fish_id`.
pub fn resolve_fish_winner<'a>(
    a: (&'a str, bool, i64),
    b: (&'a str, bool, i64),
) -> (&'a str, &'a str, FishWinReason) {
    match (a.1, b.1) {
        (true, false) => (a.0, b.0, FishWinReason::MasterPrecedence),
        (false, true) => (b.0, a.0, FishWinReason::MasterPrecedence),
        _ => {
            if a.2 < b.2 || (a.2 == b.2 && a.0 <= b.0) {
                (a.0, b.0, FishWinReason::AgePrecedence)
            } else {
                (b.0, a.0, FishWinReason::AgePrecedence)
            }
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(deny_unknown_fields)]
pub struct CoarseRegion {
    pub lat: f64,
    pub lon: f64,
    pub precision_km: f64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum IdentityTier {
    #[default]
    Unverified,
    BiometricOnly,
    KycIdVerified,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(deny_unknown_fields)]
pub struct FaceCheckPulse {
    pub fish_id: String,
    pub event_kind: FaceCheckEventKind,
    #[serde(default)]
    pub identity_tier: IdentityTier,
    #[serde(default)]
    pub is_master: bool,
    #[serde(default)]
    pub consumed_fish_id: Option<String>,
    #[serde(default)]
    pub peer_is_master: Option<bool>,
    #[serde(default)]
    pub peer_born_at_ms: Option<i64>,
    pub event_hash: String,
    #[serde(default)]
    pub coarse_region: Option<CoarseRegion>,
    pub occurred_at_ms: i64,
}

impl FaceCheckPulse {
    fn is_valid_hex64(s: &str) -> bool {
        s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    }

    pub fn validate_privacy(&self) -> Result<(), DomainError> {
        if !Self::is_valid_hex64(&self.fish_id) {
            return Err(DomainError::InvalidFishId);
        }
        if let Some(ref peer) = self.consumed_fish_id {
            if !Self::is_valid_hex64(peer) {
                return Err(DomainError::InvalidFishId);
            }
        }
        if self.event_kind == FaceCheckEventKind::Consume && self.consumed_fish_id.is_none() {
            return Err(DomainError::InvalidFishId);
        }
        if let Some(region) = self.coarse_region {
            if !region.lat.is_finite() || !(-90.0..=90.0).contains(&region.lat) {
                return Err(DomainError::InvalidLatitude(region.lat.to_string()));
            }
            if !region.lon.is_finite() || !(-180.0..=180.0).contains(&region.lon) {
                return Err(DomainError::InvalidLongitude(region.lon.to_string()));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct BioPulseTickEvent {
    pub fish_id: String,
    pub event_kind: FaceCheckEventKind,
    pub identity_tier: IdentityTier,
    pub is_master: bool,
    pub consumed_fish_id: Option<String>,
    pub peer_is_master: Option<bool>,
    pub peer_born_at_ms: Option<i64>,
    pub fragment: TwoCharFragment,
    pub coarse_region: Option<CoarseRegion>,
    pub occurred_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ConsumedFishRecord {
    pub consumption_id: String,
    pub winner_fish_id: String,
    pub consumed_fish_id: String,
    pub win_reason: FishWinReason,
    pub tick_unix_sec: i64,
    pub pulse_hash: String,
    pub consumed_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct FishDietSummary {
    pub window: FishDietWindow,
    pub from_ms: i64,
    pub to_ms: i64,
    pub total_verifications: usize,
    pub verifications: Vec<BioSnapshotReceipt>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct FishProfile {
    pub fish_id: String,
    pub resolved_from_fish_id: Option<String>,
    pub is_master: bool,
    pub identity_tier: IdentityTier,
    pub born_at_ms: i64,
    pub consumed_fish: Vec<ConsumedFishRecord>,
    pub diet: FishDietSummary,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct BioSnapshotReceipt {
    pub receipt_id: String,
    pub fish_id: String,
    pub event_kind: FaceCheckEventKind,
    pub identity_tier: IdentityTier,
    pub extracted_fragment: TwoCharFragment,
    pub tick_unix_sec: i64,
    pub pulse_hash: String,
    pub occurred_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct GeographicAccountEvent {
    pub media_url_or_title: String,
    pub payload_digest_hex: String,
}
```

Create `crates/digitalterrakey-domain/src/maritime.rs`:
```rust
use crate::TwoCharFragment;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum MaritimeDropKind {
    VesselArrival,
    AisPosition,
    CustomsClearance,
    PortManifest,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Lighthouse {
    pub lighthouse_id: String,
    pub name: String,
    pub port_unlocode: String,
    pub country_code: String,
    pub customs_authority: String,
    pub lat: f64,
    pub lon: f64,
    pub range_km: f64,
    pub last_fragment: TwoCharFragment,
    pub updated_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(deny_unknown_fields)]
pub struct VesselDockPayload {
    pub vessel_ref: String,
    pub drop_kind: MaritimeDropKind,
    #[serde(default)]
    pub customs_ref_hash: Option<String>,
    pub payload_digest_hex: String,
    #[serde(default)]
    pub docked_at_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct LighthouseDropEvent {
    pub arrival_id: String,
    pub lighthouse_id: String,
    pub port_unlocode: String,
    pub lat: f64,
    pub lon: f64,
    pub vessel_ref: String,
    pub drop_kind: MaritimeDropKind,
    pub customs_ref_hash: Option<String>,
    pub payload_digest_hex: String,
    pub fragment: TwoCharFragment,
    pub docked_at_ms: i64,
}
```

Create `crates/digitalterrakey-domain/src/threat.rs`:
```rust
use crate::TwoCharFragment;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum KrakenKind {
    HoneypotTrip,
    InternetOutage,
    DdosSpike,
    SimulatedKraken,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum AlertSeverity {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(deny_unknown_fields)]
pub struct HoneypotEventInput {
    pub sensor_id: String,
    pub region_name: String,
    pub lat: f64,
    pub lon: f64,
    pub attack_vector: String,
    #[serde(default)]
    pub source_asn: Option<String>,
    pub payload_digest_hex: String,
    pub severity: AlertSeverity,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(deny_unknown_fields)]
pub struct SimulateKrakenInput {
    pub region_name: String,
    pub lat: f64,
    pub lon: f64,
    #[serde(default = "default_kraken_radius")]
    pub radius_km: f64,
    pub severity: AlertSeverity,
    pub summary: String,
}

fn default_kraken_radius() -> f64 {
    800.0
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct KrakenAlert {
    pub alert_id: String,
    pub kind: KrakenKind,
    pub severity: AlertSeverity,
    pub is_simulation: bool,
    pub region_name: String,
    pub lat: f64,
    pub lon: f64,
    pub radius_km: f64,
    pub summary: String,
    pub fragment: TwoCharFragment,
    pub detected_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct PingCurrent {
    pub target_id: String,
    pub org_group: String,
    pub url: String,
    pub lat: f64,
    pub lon: f64,
    pub is_up: bool,
    pub rtt_ms: f64,
    pub tide_height_index: f64,
    pub current_knots: f64,
    pub fragment: TwoCharFragment,
    pub probed_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct HeatmapCell {
    pub quadkey: u64,
    pub lat: f64,
    pub lon: f64,
    pub active_signals: u64,
    pub intensity: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct TopPlaceInsight {
    pub place_id: String,
    pub name: String,
    pub lat: f64,
    pub lon: f64,
    pub distance_km: f64,
    pub probe_hits: u64,
    pub presence_state: crate::PresenceState,
    pub niche_alert: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct IssuedApiKeyResponse {
    pub key_id: String,
    pub client_name: String,
    pub scopes: Vec<String>,
    pub api_key_once: String,
    pub created_at_ms: i64,
}
```

Create `crates/digitalterrakey-domain/src/beacon.rs`:
```rust
use crate::{
    BioPulseTickEvent, BuoyTickState, EntropyHealth, KrakenAlert, LighthouseDropEvent, WaveFront,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct PublicPulse {
    pub architect_version: String,
    pub spec_sha256: String,
    pub tick_unix_sec: i64,
    pub prev_pulse_hash: String,
    pub buoys_merkle_root: String,
    pub tide_batch_hash: String,
    pub pulse_hash: String,
    pub canonical_bytes_hex: String,
    pub signature_hex: String,
    pub health_status: EntropyHealth,
    pub tide_count: u32,
    pub bio_count: u32,
    pub maritime_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct MerkleProofStep {
    pub sibling_hex: String,
    pub is_left: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct MerkleInclusionProof {
    pub tick_unix_sec: i64,
    pub buoy_id: String,
    pub leaf_hex: String,
    pub root_hex: String,
    pub steps: Vec<MerkleProofStep>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct StreamTickMessage {
    pub pulse: PublicPulse,
    pub buoys: Vec<BuoyTickState>,
    pub active_waves: Vec<WaveFront>,
    pub bio_events: Vec<BioPulseTickEvent>,
    pub maritime_events: Vec<LighthouseDropEvent>,
    pub kraken_alerts: Vec<KrakenAlert>,
}
```

Create `crates/digitalterrakey-domain/src/reef.rs`:
```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum WaterType {
    Saltwater,
    Freshwater,
    Estuary,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum EcosystemKind {
    CoralReef,
    Atoll,
    AbyssalTrench,
    Shoal,
    PelagicCloud,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum PresenceState {
    PhysicalAndDigital,
    DigitalOnly,
    PhysicalOnly,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct OpportunitySignal {
    pub signal_id: String,
    pub reef_id: String,
    pub category: String,
    pub confidence: f32,
    pub detected_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ReefEcosystem {
    pub reef_id: String,
    pub name: String,
    pub lat: f64,
    pub lon: f64,
    pub depth_m: f64,
    pub water_type: WaterType,
    pub ecosystem_kind: EcosystemKind,
    pub presence_state: PresenceState,
    pub opportunity_signals: Vec<OpportunitySignal>,
    pub updated_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(deny_unknown_fields)]
pub struct ProbedPlaceInput {
    pub place_id: String,
    pub name: String,
    pub lat: f64,
    pub lon: f64,
    #[serde(default)]
    pub has_website: bool,
    #[serde(default)]
    pub has_app: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum ProbeIdentityState {
    AnonymousDigital,
    FacecheckBiometric,
    FacecheckKycVerified,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ProbeScanResponse {
    pub probe_identity_state: ProbeIdentityState,
    pub resolved_fish_id: Option<String>,
    pub places: Vec<SignedPlaceBeacon>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct SignedPlaceBeacon {
    pub place_id: String,
    pub name: String,
    pub lat: f64,
    pub lon: f64,
    pub distance_m: f64,
    pub quadkey: u64,
    pub presence_state: PresenceState,
    pub niche_alert: bool,
    pub architect_version: String,
    pub tick_unix_sec: i64,
    pub place_hash_hex: String,
    pub fragment: TwoCharFragment,
    pub signature_hex: String,
}
```

- [ ] **Step 6: Run native tests and WASM cross-compile check**

Run:
```bash
export PATH="$HOME/.cargo/bin:$PATH"
cargo test -p digitalterrakey-domain
cargo check --target wasm32-unknown-unknown -p digitalterrakey-domain --no-default-features
```
Expected: All 5 unit tests PASS and `wasm32-unknown-unknown` check succeeds with zero errors.

- [ ] **Step 7: Commit Task 1**

```bash
git add -- .gitignore Cargo.toml docs/architect/v1.0.0.md crates/digitalterrakey-domain/Cargo.toml crates/digitalterrakey-domain/src/lib.rs crates/digitalterrakey-domain/src/architect.rs crates/digitalterrakey-domain/src/entropy.rs crates/digitalterrakey-domain/src/spatial.rs crates/digitalterrakey-domain/src/tide.rs crates/digitalterrakey-domain/src/maritime.rs crates/digitalterrakey-domain/src/threat.rs crates/digitalterrakey-domain/src/beacon.rs crates/digitalterrakey-domain/src/reef.rs crates/digitalterrakey-domain/src/error.rs
git commit -m "feat(domain): initialize Rust workspace, ARCHITECT:v1.0.0 manifest, and domain types"
```

---

### Task 2: `digitalterrakey-crypto` Part 1 — 2-Char Fragment Extraction, Domain Hashing, Merkle Proofs & Signed Canonical `PublicPulse`

**Files:**
- Modify: `Cargo.toml` (add `"crates/digitalterrakey-crypto"` to `workspace.members`)
- Create: `crates/digitalterrakey-crypto/Cargo.toml`
- Create: `crates/digitalterrakey-crypto/src/lib.rs`
- Create: `crates/digitalterrakey-crypto/src/fragment.rs`
- Create: `crates/digitalterrakey-crypto/src/merkle.rs`
- Create: `crates/digitalterrakey-crypto/src/beacon.rs`

**Interfaces:**
- Consumes: `digitalterrakey_domain::{ARCHITECT_DOMAIN_PREFIX, ARCHITECT_V1_MANIFEST_BYTES, ARCHITECT_VERSION, PROTOCOL_BINARY_VERSION, BuoyTickState, EntropyHealth, FaceCheckEventKind, MerkleInclusionProof, MerkleProofStep, PublicPulse, TwoCharFragment}`
- Produces:
  - `digitalterrakey_crypto::CryptoError`
  - `digitalterrakey_crypto::compute_spec_sha256(bytes: &[u8]) -> [u8; 32]` and `architect_v1_spec_sha256_hex() -> String`
  - `digitalterrakey_crypto::extract_two_char_from_digest(digest: &[u8; 32]) -> TwoCharFragment`
  - `digitalterrakey_crypto::compute_buoy_root(buoy_id: &str, observed_at_ms: i64, raw_telemetry: &[u8]) -> [u8; 32]`
  - `digitalterrakey_crypto::compute_tide_event_fragment(source_id: &str, event_bytes: &[u8], fetched_at_ns: u64) -> TwoCharFragment`
  - `digitalterrakey_crypto::compute_bio_heartbeat_fragment(fish_id: &str, kind: FaceCheckEventKind, identity_tier: IdentityTier, event_hash: &str, occurred_at_ms: i64) -> TwoCharFragment`
  - `digitalterrakey_crypto::compute_maritime_drop_fragment(lighthouse_id: &str, port_unlocode: &str, drop_kind: MaritimeDropKind, vessel_ref: &str, payload_digest_hex: &str, docked_at_ms: i64) -> TwoCharFragment`
  - `digitalterrakey_crypto::compute_tide_batch_hash(tide_fragments: &[TwoCharFragment], bio_fragments: &[TwoCharFragment], maritime_fragments: &[TwoCharFragment]) -> [u8; 32]`
  - `digitalterrakey_crypto::BuoyMerkleTree::from_buoy_states(states: &[BuoyTickState]) -> Self` with `.root() -> [u8; 32]`, `.proof_for_buoy(tick_unix_sec: i64, buoy_id: &str) -> Option<MerkleInclusionProof>`
  - `digitalterrakey_crypto::verify_merkle_proof(proof: &MerkleInclusionProof) -> bool`
  - `digitalterrakey_crypto::canonical_pulse_bytes(architect_version: &str, spec_sha256: &[u8; 32], tick_unix_sec: i64, prev_pulse_hash: &[u8; 32], buoys_merkle_root: &[u8; 32], tide_batch_hash: &[u8; 32]) -> Vec<u8>`
  - `digitalterrakey_crypto::BeaconSigner::from_seed(seed: [u8; 32]) -> Self` with `.public_key_hex() -> String`, `.sign_pulse(...) -> PublicPulse`
  - `digitalterrakey_crypto::verify_public_pulse(pulse: &PublicPulse, public_key_hex: &str) -> Result<(), CryptoError>`

- [ ] **Step 1: Add `crates/digitalterrakey-crypto` to root `Cargo.toml` and create `crates/digitalterrakey-crypto/Cargo.toml`**

Modify `Cargo.toml` `members`:
```toml
members = [
    "crates/digitalterrakey-domain",
    "crates/digitalterrakey-crypto",
]
```

Create `crates/digitalterrakey-crypto/Cargo.toml`:
```toml
[package]
name = "digitalterrakey-crypto"
version.workspace = true
edition.workspace = true

[dependencies]
digitalterrakey-domain = { path = "../digitalterrakey-domain", default-features = false }
blake3.workspace = true
sha3.workspace = true
sha2.workspace = true
hmac.workspace = true
hkdf.workspace = true
argon2.workspace = true
ed25519-dalek.workspace = true
x25519-dalek.workspace = true
k256.workspace = true
bip39.workspace = true
zeroize.workspace = true
rand_core.workspace = true
subtle.workspace = true
hex.workspace = true
base64.workspace = true
thiserror.workspace = true

[target.'cfg(target_arch = "wasm32")'.dependencies]
getrandom.workspace = true
```

- [ ] **Step 2: Write failing tests in `crates/digitalterrakey-crypto/src/lib.rs`**

Create `crates/digitalterrakey-crypto/src/lib.rs`:
```rust
pub mod beacon;
pub mod fragment;
pub mod merkle;

pub use beacon::*;
pub use fragment::*;
pub use merkle::*;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum CryptoError {
    #[error("invalid hex encoding: {0}")]
    InvalidHex(String),
    #[error("invalid key length: expected {expected}, got {actual}")]
    InvalidKeyLength { expected: usize, actual: usize },
    #[error("invalid signature")]
    InvalidSignature,
    #[error("canonical pulse hash mismatch")]
    PulseHashMismatch,
    #[error("invalid HD derivation path: {0}")]
    InvalidDerivationPath(String),
    #[error("kdf failure: {0}")]
    KdfFailed(String),
}

#[cfg(test)]
mod part1_tests {
    use super::*;
    use digitalterrakey_domain::*;

    #[test]
    fn extract_two_char_handles_normal_and_both_fallbacks() {
        // Normal: 0x0a => "0a...", first digit '0', first alpha 'a'
        let mut d_norm = [0u8; 32];
        d_norm[0] = 0x7c;
        assert_eq!(extract_two_char_from_digest(&d_norm).as_str(), "7c");

        // All alpha hex: 0xaa repeated -> fallback digit = 0xaa % 10 = 170 % 10 = 0
        let d_all_alpha = [0xaa_u8; 32];
        assert_eq!(extract_two_char_from_digest(&d_all_alpha).as_str(), "0a");

        // All decimal hex: 0x12 repeated -> fallback alpha = b"abcdef"[0x12 % 6] = b"abcdef"[0] = 'a'
        let d_all_digits = [0x12_u8; 32];
        assert_eq!(extract_two_char_from_digest(&d_all_digits).as_str(), "1a");
    }

    #[test]
    fn merkle_proof_verifies_every_buoy_and_rejects_tampering() {
        let states: Vec<BuoyTickState> = (0..5)
            .map(|i| BuoyTickState {
                buoy_id: format!("NDBC-4100{i}"),
                name: format!("Buoy {i}"),
                source_kind: BuoySourceKind::NoaaNdbc,
                lat: 20.0 + i as f64,
                lon: -80.0 - i as f64,
                root_hex: hex::encode(compute_buoy_root(&format!("NDBC-4100{i}"), 1700000000000, b"wave=1.2m")),
                current_fragment: TwoCharFragment::new(char::from(b'0' + i as u8), 'a').unwrap(),
                last_observed_at_ms: 1700000000000,
            })
            .collect();

        let tree = BuoyMerkleTree::from_buoy_states(&states);
        for s in &states {
            let mut proof = tree.proof_for_buoy(1700000001, &s.buoy_id).expect("proof exists");
            assert!(verify_merkle_proof(&proof));
            // Tamper leaf
            proof.leaf_hex = "00".repeat(32);
            assert!(!verify_merkle_proof(&proof));
        }
    }

    #[test]
    fn canonical_pulse_signing_and_verification_roundtrip() {
        let signer = BeaconSigner::from_seed([42u8; 32]);
        let states = vec![BuoyTickState {
            buoy_id: "NDBC-46026".into(),
            name: "San Francisco".into(),
            source_kind: BuoySourceKind::NoaaNdbc,
            lat: 37.75,
            lon: -122.83,
            root_hex: hex::encode(compute_buoy_root("NDBC-46026", 1700000000000, b"w=2.1")),
            current_fragment: TwoCharFragment::new('7', 'f').unwrap(),
            last_observed_at_ms: 1700000000000,
        }];
        let tree = BuoyMerkleTree::from_buoy_states(&states);
        let tide_frags = vec![compute_tide_event_fragment("gdelt", b"breaking-news-1", 12345)];
        let bio_frags = vec![compute_bio_heartbeat_fragment(
            &"a".repeat(64),
            FaceCheckEventKind::Birth,
            IdentityTier::KycIdVerified,
            "facecheck-evt-hash",
            1700000000000,
        )];
        let maritime_frags = vec![compute_maritime_drop_fragment(
            "LH-MXZLO",
            "MXZLO",
            MaritimeDropKind::CustomsClearance,
            "MMSI-345001234",
            "abcdef0123456789",
            1700000000000,
        )];
        let tide_hash = compute_tide_batch_hash(&tide_frags, &bio_frags, &maritime_frags);

        let pulse = signer.sign_pulse(
            1700000001,
            [0u8; 32],
            tree.root(),
            tide_hash,
            EntropyHealth::Healthy,
            tide_frags.len() as u32,
            bio_frags.len() as u32,
            maritime_frags.len() as u32,
        );
        verify_public_pulse(&pulse, &signer.public_key_hex()).unwrap();

        let mut tampered = pulse.clone();
        tampered.tick_unix_sec += 1;
        assert!(verify_public_pulse(&tampered, &signer.public_key_hex()).is_err());
    }
}
```

- [ ] **Step 3: Run tests to verify failure**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-crypto`
Expected: FAIL with missing `fragment.rs`, `merkle.rs`, `beacon.rs`.

- [ ] **Step 4: Implement `fragment.rs`, `merkle.rs`, and `beacon.rs`**

Create `crates/digitalterrakey-crypto/src/fragment.rs`:
```rust
use digitalterrakey_domain::{
    FaceCheckEventKind, IdentityTier, KrakenKind, MaritimeDropKind, TwoCharFragment,
    ARCHITECT_DOMAIN_PREFIX, ARCHITECT_V1_MANIFEST_BYTES,
};
use sha2::{Digest as Sha2Digest, Sha256};
use sha3::Sha3_256;

pub fn compute_spec_sha256(bytes: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher.finalize().into()
}

pub fn architect_v1_spec_sha256() -> [u8; 32] {
    compute_spec_sha256(ARCHITECT_V1_MANIFEST_BYTES)
}

pub fn architect_v1_spec_sha256_hex() -> String {
    hex::encode(architect_v1_spec_sha256())
}

pub fn extract_two_char_from_digest(digest: &[u8; 32]) -> TwoCharFragment {
    let hex_str = hex::encode(digest);
    let digit = hex_str
        .chars()
        .find(|c| c.is_ascii_digit())
        .unwrap_or_else(|| char::from(b'0' + (digest[0] % 10)));
    let alpha = hex_str
        .chars()
        .find(|c| matches!(c, 'a'..='f'))
        .unwrap_or_else(|| char::from(b"abcdef"[(digest[1] % 6) as usize]));
    TwoCharFragment::new(digit, alpha).expect("guaranteed valid two-char fragment")
}

pub fn compute_buoy_root(buoy_id: &str, observed_at_ms: i64, raw_telemetry: &[u8]) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(format!("{ARCHITECT_DOMAIN_PREFIX}:BUOY_ROOT").as_bytes());
    hasher.update(&(buoy_id.len() as u32).to_be_bytes());
    hasher.update(buoy_id.as_bytes());
    hasher.update(&observed_at_ms.to_be_bytes());
    hasher.update(&(raw_telemetry.len() as u64).to_be_bytes());
    hasher.update(raw_telemetry);
    *hasher.finalize().as_bytes()
}

pub fn compute_tide_event_fragment(
    source_id: &str,
    event_bytes: &[u8],
    fetched_at_ns: u64,
) -> TwoCharFragment {
    let mut hasher = Sha3_256::new();
    hasher.update(format!("{ARCHITECT_DOMAIN_PREFIX}:TIDE_EVENT").as_bytes());
    hasher.update(&(source_id.len() as u32).to_be_bytes());
    hasher.update(source_id.as_bytes());
    hasher.update(&(event_bytes.len() as u64).to_be_bytes());
    hasher.update(event_bytes);
    hasher.update(&fetched_at_ns.to_be_bytes());
    let digest: [u8; 32] = hasher.finalize().into();
    extract_two_char_from_digest(&digest)
}

pub fn compute_bio_heartbeat_fragment(
    fish_id: &str,
    kind: FaceCheckEventKind,
    identity_tier: IdentityTier,
    event_hash: &str,
    occurred_at_ms: i64,
) -> TwoCharFragment {
    let kind_tag: &[u8] = match kind {
        FaceCheckEventKind::Birth => b"birth",
        FaceCheckEventKind::Heartbeat => b"heartbeat",
        FaceCheckEventKind::Consume => b"consume",
    };
    let tier_tag: &[u8] = match identity_tier {
        IdentityTier::Unverified => b"unverified",
        IdentityTier::BiometricOnly => b"biometric_only",
        IdentityTier::KycIdVerified => b"kyc_id_verified",
    };
    let mut hasher = Sha3_256::new();
    hasher.update(format!("{ARCHITECT_DOMAIN_PREFIX}:BIO_HEARTBEAT").as_bytes());
    hasher.update(fish_id.as_bytes());
    hasher.update(kind_tag);
    hasher.update(tier_tag);
    hasher.update(&(event_hash.len() as u32).to_be_bytes());
    hasher.update(event_hash.as_bytes());
    hasher.update(&occurred_at_ms.to_be_bytes());
    let digest: [u8; 32] = hasher.finalize().into();
    extract_two_char_from_digest(&digest)
}

pub fn compute_maritime_drop_fragment(
    lighthouse_id: &str,
    port_unlocode: &str,
    drop_kind: MaritimeDropKind,
    vessel_ref: &str,
    payload_digest_hex: &str,
    docked_at_ms: i64,
) -> TwoCharFragment {
    let kind_tag: &[u8] = match drop_kind {
        MaritimeDropKind::VesselArrival => b"vessel_arrival",
        MaritimeDropKind::AisPosition => b"ais_position",
        MaritimeDropKind::CustomsClearance => b"customs_clearance",
        MaritimeDropKind::PortManifest => b"port_manifest",
    };
    let mut hasher = Sha3_256::new();
    hasher.update(format!("{ARCHITECT_DOMAIN_PREFIX}:MARITIME_DROP").as_bytes());
    hasher.update(&(lighthouse_id.len() as u32).to_be_bytes());
    hasher.update(lighthouse_id.as_bytes());
    hasher.update(port_unlocode.as_bytes());
    hasher.update(kind_tag);
    hasher.update(&(vessel_ref.len() as u32).to_be_bytes());
    hasher.update(vessel_ref.as_bytes());
    hasher.update(&(payload_digest_hex.len() as u32).to_be_bytes());
    hasher.update(payload_digest_hex.as_bytes());
    hasher.update(&docked_at_ms.to_be_bytes());
    let digest: [u8; 32] = hasher.finalize().into();
    extract_two_char_from_digest(&digest)
}

pub fn compute_kraken_alert_fragment(
    alert_id: &str,
    kind: KrakenKind,
    region_name: &str,
    payload_digest_hex: &str,
    detected_at_ms: i64,
) -> TwoCharFragment {
    let kind_tag: &[u8] = match kind {
        KrakenKind::HoneypotTrip => b"honeypot_trip",
        KrakenKind::InternetOutage => b"internet_outage",
        KrakenKind::DdosSpike => b"ddos_spike",
        KrakenKind::SimulatedKraken => b"simulated_kraken",
    };
    let mut hasher = Sha3_256::new();
    hasher.update(format!("{ARCHITECT_DOMAIN_PREFIX}:KRAKEN_ALERT").as_bytes());
    hasher.update(&(alert_id.len() as u32).to_be_bytes());
    hasher.update(alert_id.as_bytes());
    hasher.update(kind_tag);
    hasher.update(&(region_name.len() as u32).to_be_bytes());
    hasher.update(region_name.as_bytes());
    hasher.update(payload_digest_hex.as_bytes());
    hasher.update(&detected_at_ms.to_be_bytes());
    let digest: [u8; 32] = hasher.finalize().into();
    extract_two_char_from_digest(&digest)
}

pub fn compute_ping_current_fragment(
    target_id: &str,
    org_group: &str,
    rtt_ms: f64,
    is_up: bool,
    probed_at_ms: i64,
) -> TwoCharFragment {
    let mut hasher = Sha3_256::new();
    hasher.update(format!("{ARCHITECT_DOMAIN_PREFIX}:PING_CURRENT").as_bytes());
    hasher.update(target_id.as_bytes());
    hasher.update(org_group.as_bytes());
    hasher.update(&rtt_ms.to_bits().to_be_bytes());
    hasher.update(&[u8::from(is_up)]);
    hasher.update(&probed_at_ms.to_be_bytes());
    let digest: [u8; 32] = hasher.finalize().into();
    extract_two_char_from_digest(&digest)
}

pub fn compute_tide_batch_hash(
    tide_fragments: &[TwoCharFragment],
    bio_fragments: &[TwoCharFragment],
    maritime_fragments: &[TwoCharFragment],
) -> [u8; 32] {
    let mut hasher = Sha3_256::new();
    hasher.update(format!("{ARCHITECT_DOMAIN_PREFIX}:TIDE_BATCH").as_bytes());
    hasher.update(&(tide_fragments.len() as u32).to_be_bytes());
    for f in tide_fragments {
        hasher.update(f.as_str().as_bytes());
    }
    hasher.update(&(bio_fragments.len() as u32).to_be_bytes());
    for f in bio_fragments {
        hasher.update(f.as_str().as_bytes());
    }
    hasher.update(&(maritime_fragments.len() as u32).to_be_bytes());
    for f in maritime_fragments {
        hasher.update(f.as_str().as_bytes());
    }
    hasher.finalize().into()
}
```

Create `crates/digitalterrakey-crypto/src/merkle.rs`:
```rust
use digitalterrakey_domain::{
    BuoyTickState, MerkleInclusionProof, MerkleProofStep, ARCHITECT_DOMAIN_PREFIX,
};

fn hash_leaf(state: &BuoyTickState) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(format!("{ARCHITECT_DOMAIN_PREFIX}:BUOY_LEAF").as_bytes());
    hasher.update(&(state.buoy_id.len() as u32).to_be_bytes());
    hasher.update(state.buoy_id.as_bytes());
    hasher.update(state.root_hex.as_bytes());
    hasher.update(state.current_fragment.as_str().as_bytes());
    hasher.update(&state.last_observed_at_ms.to_be_bytes());
    *hasher.finalize().as_bytes()
}

fn hash_node(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(format!("{ARCHITECT_DOMAIN_PREFIX}:MERKLE_NODE").as_bytes());
    hasher.update(left);
    hasher.update(right);
    *hasher.finalize().as_bytes()
}

#[derive(Debug, Clone)]
pub struct BuoyMerkleTree {
    buoy_ids: Vec<String>,
    levels: Vec<Vec<[u8; 32]>>,
}

impl BuoyMerkleTree {
    pub fn from_buoy_states(states: &[BuoyTickState]) -> Self {
        let mut sorted: Vec<&BuoyTickState> = states.iter().collect();
        sorted.sort_by(|a, b| a.buoy_id.cmp(&b.buoy_id));

        if sorted.is_empty() {
            let empty_root = *blake3::hash(format!("{ARCHITECT_DOMAIN_PREFIX}:EMPTY_BUOYS").as_bytes()).as_bytes();
            return Self {
                buoy_ids: Vec::new(),
                levels: vec![vec![empty_root]],
            };
        }

        let buoy_ids: Vec<String> = sorted.iter().map(|s| s.buoy_id.clone()).collect();
        let leaves: Vec<[u8; 32]> = sorted.iter().map(|s| hash_leaf(s)).collect();
        let mut levels = vec![leaves];

        while levels.last().expect("non-empty").len() > 1 {
            let prev = levels.last().expect("non-empty");
            let mut next = Vec::with_capacity(prev.len().div_ceil(2));
            let mut idx = 0;
            while idx < prev.len() {
                let left = prev[idx];
                let right = if idx + 1 < prev.len() { prev[idx + 1] } else { left };
                next.push(hash_node(&left, &right));
                idx += 2;
            }
            levels.push(next);
        }

        Self { buoy_ids, levels }
    }

    pub fn root(&self) -> [u8; 32] {
        self.levels.last().expect("root level")[0]
    }

    pub fn proof_for_buoy(&self, tick_unix_sec: i64, buoy_id: &str) -> Option<MerkleInclusionProof> {
        let mut idx = self.buoy_ids.iter().position(|id| id == buoy_id)?;
        let leaf = self.levels[0][idx];
        let mut steps = Vec::new();

        for level in &self.levels[..self.levels.len() - 1] {
            let is_right = idx % 2 == 1;
            let sibling_idx = if is_right {
                idx - 1
            } else if idx + 1 < level.len() {
                idx + 1
            } else {
                idx
            };
            steps.push(MerkleProofStep {
                sibling_hex: hex::encode(level[sibling_idx]),
                is_left: is_right,
            });
            idx /= 2;
        }

        Some(MerkleInclusionProof {
            tick_unix_sec,
            buoy_id: buoy_id.to_string(),
            leaf_hex: hex::encode(leaf),
            root_hex: hex::encode(self.root()),
            steps,
        })
    }
}

pub fn verify_merkle_proof(proof: &MerkleInclusionProof) -> bool {
    let Ok(leaf_vec) = hex::decode(&proof.leaf_hex) else { return false };
    let Ok(root_vec) = hex::decode(&proof.root_hex) else { return false };
    let Ok(mut current): Result<[u8; 32], _> = leaf_vec.try_into() else { return false };
    let Ok(expected_root): Result<[u8; 32], _> = root_vec.try_into() else { return false };

    for step in &proof.steps {
        let Ok(sib_vec) = hex::decode(&step.sibling_hex) else { return false };
        let Ok(sibling): Result<[u8; 32], _> = sib_vec.try_into() else { return false };
        current = if step.is_left {
            hash_node(&sibling, &current)
        } else {
            hash_node(&current, &sibling)
        };
    }
    current == expected_root
}
```

Create `crates/digitalterrakey-crypto/src/beacon.rs`:
```rust
use crate::{architect_v1_spec_sha256, CryptoError};
use digitalterrakey_domain::{
    EntropyHealth, PublicPulse, ARCHITECT_DOMAIN_PREFIX, ARCHITECT_VERSION, PROTOCOL_BINARY_VERSION,
};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use sha3::{Digest, Sha3_256};

pub fn canonical_pulse_bytes(
    architect_version: &str,
    spec_sha256: &[u8; 32],
    tick_unix_sec: i64,
    prev_pulse_hash: &[u8; 32],
    buoys_merkle_root: &[u8; 32],
    tide_batch_hash: &[u8; 32],
) -> Vec<u8> {
    let v_bytes = architect_version.as_bytes();
    let mut out = Vec::with_capacity(2 + 2 + v_bytes.len() + 32 + 8 + 32 + 32 + 32);
    out.extend_from_slice(&PROTOCOL_BINARY_VERSION.to_be_bytes());
    out.extend_from_slice(&(v_bytes.len() as u16).to_be_bytes());
    out.extend_from_slice(v_bytes);
    out.extend_from_slice(spec_sha256);
    out.extend_from_slice(&tick_unix_sec.to_be_bytes());
    out.extend_from_slice(prev_pulse_hash);
    out.extend_from_slice(buoys_merkle_root);
    out.extend_from_slice(tide_batch_hash);
    out
}

pub fn hash_canonical_pulse(canonical_bytes: &[u8]) -> [u8; 32] {
    let mut hasher = Sha3_256::new();
    hasher.update(format!("{ARCHITECT_DOMAIN_PREFIX}:PUBLIC_PULSE").as_bytes());
    hasher.update(canonical_bytes);
    hasher.finalize().into()
}

pub struct BeaconSigner {
    signing_key: SigningKey,
}

impl BeaconSigner {
    pub fn from_seed(seed: [u8; 32]) -> Self {
        Self {
            signing_key: SigningKey::from_bytes(&seed),
        }
    }

    pub fn public_key_hex(&self) -> String {
        hex::encode(self.signing_key.verifying_key().to_bytes())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn sign_pulse(
        &self,
        tick_unix_sec: i64,
        prev_pulse_hash: [u8; 32],
        buoys_merkle_root: [u8; 32],
        tide_batch_hash: [u8; 32],
        health_status: EntropyHealth,
        tide_count: u32,
        bio_count: u32,
        maritime_count: u32,
    ) -> PublicPulse {
        let spec_sha = architect_v1_spec_sha256();
        let canonical = canonical_pulse_bytes(
            ARCHITECT_VERSION,
            &spec_sha,
            tick_unix_sec,
            &prev_pulse_hash,
            &buoys_merkle_root,
            &tide_batch_hash,
        );
        let pulse_hash = hash_canonical_pulse(&canonical);
        let sig: Signature = self.signing_key.sign(&pulse_hash);

        PublicPulse {
            architect_version: ARCHITECT_VERSION.to_string(),
            spec_sha256: hex::encode(spec_sha),
            tick_unix_sec,
            prev_pulse_hash: hex::encode(prev_pulse_hash),
            buoys_merkle_root: hex::encode(buoys_merkle_root),
            tide_batch_hash: hex::encode(tide_batch_hash),
            pulse_hash: hex::encode(pulse_hash),
            canonical_bytes_hex: hex::encode(canonical),
            signature_hex: hex::encode(sig.to_bytes()),
            health_status,
            tide_count,
            bio_count,
            maritime_count,
        }
    }

    pub fn sign_place_probe(
        &self,
        place_id: &str,
        name: &str,
        quadkey: u64,
        presence_state: digitalterrakey_domain::PresenceState,
        tick_unix_sec: i64,
        pulse_hash: &[u8; 32],
    ) -> ([u8; 32], digitalterrakey_domain::TwoCharFragment, String) {
        let state_tag: &[u8] = match presence_state {
            digitalterrakey_domain::PresenceState::PhysicalAndDigital => b"physical_and_digital",
            digitalterrakey_domain::PresenceState::DigitalOnly => b"digital_only",
            digitalterrakey_domain::PresenceState::PhysicalOnly => b"physical_only",
        };
        let mut h = Sha3_256::new();
        h.update(format!("{ARCHITECT_DOMAIN_PREFIX}:PLACE_PROBE").as_bytes());
        h.update(&(place_id.len() as u32).to_be_bytes());
        h.update(place_id.as_bytes());
        h.update(&(name.len() as u32).to_be_bytes());
        h.update(name.as_bytes());
        h.update(&quadkey.to_be_bytes());
        h.update(state_tag);
        h.update(&tick_unix_sec.to_be_bytes());
        h.update(pulse_hash);
        let digest: [u8; 32] = h.finalize().into();
        let frag = crate::extract_two_char_from_digest(&digest);
        let sig: Signature = self.signing_key.sign(&digest);
        (digest, frag, hex::encode(sig.to_bytes()))
    }
}

pub fn verify_place_signature(place_hash_hex: &str, signature_hex: &str, public_key_hex: &str) -> Result<(), CryptoError> {
    let pk_arr: [u8; 32] = hex::decode(public_key_hex)
        .map_err(|e| CryptoError::InvalidHex(e.to_string()))?
        .try_into()
        .map_err(|_| CryptoError::InvalidSignature)?;
    let vk = VerifyingKey::from_bytes(&pk_arr).map_err(|_| CryptoError::InvalidSignature)?;
    let hash_bytes: [u8; 32] = hex::decode(place_hash_hex)
        .map_err(|e| CryptoError::InvalidHex(e.to_string()))?
        .try_into()
        .map_err(|_| CryptoError::PulseHashMismatch)?;
    let sig_bytes: [u8; 64] = hex::decode(signature_hex)
        .map_err(|e| CryptoError::InvalidHex(e.to_string()))?
        .try_into()
        .map_err(|_| CryptoError::InvalidSignature)?;
    vk.verify(&hash_bytes, &Signature::from_bytes(&sig_bytes))
        .map_err(|_| CryptoError::InvalidSignature)
}

pub fn verify_public_pulse(pulse: &PublicPulse, public_key_hex: &str) -> Result<(), CryptoError> {
    let pk_bytes = hex::decode(public_key_hex).map_err(|e| CryptoError::InvalidHex(e.to_string()))?;
    let pk_arr: [u8; 32] = pk_bytes.try_into().map_err(|v: Vec<u8>| CryptoError::InvalidKeyLength {
        expected: 32,
        actual: v.len(),
    })?;
    let verifying_key = VerifyingKey::from_bytes(&pk_arr).map_err(|_| CryptoError::InvalidSignature)?;

    let spec_sha: [u8; 32] = hex::decode(&pulse.spec_sha256)
        .map_err(|e| CryptoError::InvalidHex(e.to_string()))?
        .try_into()
        .map_err(|_| CryptoError::PulseHashMismatch)?;
    let prev: [u8; 32] = hex::decode(&pulse.prev_pulse_hash)
        .map_err(|e| CryptoError::InvalidHex(e.to_string()))?
        .try_into()
        .map_err(|_| CryptoError::PulseHashMismatch)?;
    let merkle: [u8; 32] = hex::decode(&pulse.buoys_merkle_root)
        .map_err(|e| CryptoError::InvalidHex(e.to_string()))?
        .try_into()
        .map_err(|_| CryptoError::PulseHashMismatch)?;
    let tide: [u8; 32] = hex::decode(&pulse.tide_batch_hash)
        .map_err(|e| CryptoError::InvalidHex(e.to_string()))?
        .try_into()
        .map_err(|_| CryptoError::PulseHashMismatch)?;

    let expected_canonical = canonical_pulse_bytes(
        &pulse.architect_version,
        &spec_sha,
        pulse.tick_unix_sec,
        &prev,
        &merkle,
        &tide,
    );
    if hex::encode(&expected_canonical) != pulse.canonical_bytes_hex {
        return Err(CryptoError::PulseHashMismatch);
    }

    let expected_hash = hash_canonical_pulse(&expected_canonical);
    if hex::encode(expected_hash) != pulse.pulse_hash {
        return Err(CryptoError::PulseHashMismatch);
    }

    let sig_bytes: [u8; 64] = hex::decode(&pulse.signature_hex)
        .map_err(|e| CryptoError::InvalidHex(e.to_string()))?
        .try_into()
        .map_err(|_| CryptoError::InvalidSignature)?;
    let sig = Signature::from_bytes(&sig_bytes);
    verifying_key
        .verify(&expected_hash, &sig)
        .map_err(|_| CryptoError::InvalidSignature)
}
```

- [ ] **Step 5: Run tests and WASM check**

Run:
```bash
export PATH="$HOME/.cargo/bin:$PATH"
cargo test -p digitalterrakey-crypto
cargo check --target wasm32-unknown-unknown -p digitalterrakey-crypto
```
Expected: All 3 tests PASS and WASM cross-check succeeds cleanly.

- [ ] **Step 6: Commit Task 2**

```bash
git add -- Cargo.toml crates/digitalterrakey-crypto/Cargo.toml crates/digitalterrakey-crypto/src/lib.rs crates/digitalterrakey-crypto/src/fragment.rs crates/digitalterrakey-crypto/src/merkle.rs crates/digitalterrakey-crypto/src/beacon.rs
git commit -m "feat(crypto): add 2-char extraction, buoy Merkle proofs, and signed canonical pulses"
```

---

### Task 3: `digitalterrakey-crypto` Part 2 — Zoom-Scaled KDF (`T1..T4`), `Argon2id`, Wallet Derivation (`BIP-39`, `SLIP-0010`, `BIP-32`), `ClientEntropy` & Statistical Randomness Suite

**Files:**
- Modify: `crates/digitalterrakey-crypto/src/lib.rs` (export `hd` and `kdf`)
- Create: `crates/digitalterrakey-crypto/src/hd.rs`
- Create: `crates/digitalterrakey-crypto/src/kdf.rs`
- Create: `crates/digitalterrakey-crypto/tests/statistical.rs`

**Interfaces:**
- Consumes: `digitalterrakey_domain::{DerivedKeyEnvelope, EntropyHealth, KeyFormat, SecurityTier, TwoCharFragment, ARCHITECT_DOMAIN_PREFIX, ARCHITECT_VERSION}`, `digitalterrakey_crypto::{architect_v1_spec_sha256_hex, CryptoError}`
- Produces:
  - `digitalterrakey_crypto::SecretBytes` (`ZeroizeOnDrop` wrapper around `Vec<u8>`)
  - `digitalterrakey_crypto::compute_client_entropy(micro_trace: &[u8], client_rng_32: &[u8; 32]) -> [u8; 32]`
  - `digitalterrakey_crypto::derive_slip0010_ed25519(seed: &[u8], path: &str) -> Result<([u8; 32], [u8; 32]), CryptoError>` (returns `(private_seed, public_key)`)
  - `digitalterrakey_crypto::derive_bip32_secp256k1(seed: &[u8], path: &str) -> Result<([u8; 32], [u8; 33]), CryptoError>` (returns `(private_key, compressed_public_key)`)
  - `digitalterrakey_crypto::KeyDerivationRequest<'a>` and `digitalterrakey_crypto::derive_key_material(req: KeyDerivationRequest<'_>, rng: &mut (impl rand_core::CryptoRng + rand_core::RngCore)) -> Result<DerivedKeyEnvelope, CryptoError>`

- [ ] **Step 1: Add `pub mod hd; pub mod kdf;` to `crates/digitalterrakey-crypto/src/lib.rs` and create `crates/digitalterrakey-crypto/tests/statistical.rs` as failing tests**

Modify `crates/digitalterrakey-crypto/src/lib.rs` top lines:
```rust
pub mod beacon;
pub mod fragment;
pub mod hd;
pub mod kdf;
pub mod merkle;

pub use beacon::*;
pub use fragment::*;
pub use hd::*;
pub use kdf::*;
pub use merkle::*;
```

Create `crates/digitalterrakey-crypto/tests/statistical.rs`:
```rust
use digitalterrakey_crypto::*;
use digitalterrakey_domain::*;
use rand_core::OsRng;

#[test]
fn slip0010_ed25519_matches_official_test_vector_1() {
    // Official SLIP-0010 Ed25519 Test Vector 1: seed = 000102030405060708090a0b0c0d0e0f
    let seed = hex::decode("000102030405060708090a0b0c0d0e0f").unwrap();
    let (master_priv, _) = derive_slip0010_ed25519(&seed, "m").unwrap();
    assert_eq!(
        hex::encode(master_priv),
        "2b4be7f19ee27bbf30c667b642d5f4aa69fd169872f8fc3059c08ebae2eb19e7"
    );
    let (child_priv, _) = derive_slip0010_ed25519(&seed, "m/0'").unwrap();
    assert_eq!(
        hex::encode(child_priv),
        "68e0fe46dfb67e368c75379acec591dad19df3cde26e63b93a8e704f1dade7a3"
    );
}

#[test]
fn bip32_secp256k1_matches_official_test_vector_1() {
    // Official BIP-32 Test Vector 1: seed = 000102030405060708090a0b0c0d0e0f
    let seed = hex::decode("000102030405060708090a0b0c0d0e0f").unwrap();
    let (master_priv, _) = derive_bip32_secp256k1(&seed, "m").unwrap();
    assert_eq!(
        hex::encode(master_priv),
        "e8f32e723decf4051aefac8e2c93c9c5b214313817cdb01a1494b917c8436b35"
    );
    let (child_priv, _) = derive_bip32_secp256k1(&seed, "m/0'").unwrap();
    assert_eq!(
        hex::encode(child_priv),
        "edb2e14f9ee77d26dd93b4ecede8d16ed408ce149b6cd80b0715a2d911a0afea"
    );
}

#[test]
fn all_security_tiers_and_formats_produce_exact_lengths() {
    let tiers = [
        (SecurityTier::T1Orbit, 128, 12),
        (SecurityTier::T2Coastal, 256, 24),
        (SecurityTier::T3Reef, 384, 24),
        (SecurityTier::T4FaceToFace, 512, 24),
    ];
    for (tier, expected_bits, expected_words) in tiers {
        let req_raw = KeyDerivationRequest {
            security_tier: tier,
            format: KeyFormat::RawSeed,
            tick_unix_sec: 1700000001,
            pulse_hash: [7u8; 32],
            quadkey: 0x0123_4567_89ab_cdef,
            wave_field_vector: [3u8; 64],
            interactive_picks: &[],
            client_entropy: Some([9u8; 32]),
            derivation_path: None,
            health_status: EntropyHealth::Healthy,
        };
        let env = derive_key_material(req_raw, &mut OsRng).unwrap();
        assert_eq!(env.output_bits, expected_bits);
        assert_eq!(hex::decode(&env.secret_material).unwrap().len(), expected_bits / 8);

        let req_bip = KeyDerivationRequest {
            format: KeyFormat::Bip39,
            ..req_raw
        };
        let env_bip = derive_key_material(req_bip, &mut OsRng).unwrap();
        assert_eq!(env_bip.secret_material.split_whitespace().count(), expected_words);
    }

    // Ed25519 SLIP-0010, secp256k1 BIP-32, X25519, SymmetricAead
    for (fmt, path) in [
        (KeyFormat::Ed25519, Some("m/44'/501'/0'/0'")),
        (KeyFormat::Secp256k1, Some("m/44'/60'/0'/0/0")),
        (KeyFormat::X25519, None),
        (KeyFormat::SymmetricAead, None),
    ] {
        let req = KeyDerivationRequest {
            security_tier: SecurityTier::T2Coastal,
            format: fmt,
            tick_unix_sec: 1700000001,
            pulse_hash: [5u8; 32],
            quadkey: 42,
            wave_field_vector: [1u8; 64],
            interactive_picks: &[],
            client_entropy: None,
            derivation_path: path,
            health_status: EntropyHealth::Healthy,
        };
        let env = derive_key_material(req, &mut OsRng).unwrap();
        assert_eq!(hex::decode(&env.secret_material).unwrap().len(), 32);
    }
}

#[test]
fn statistical_randomness_ten_thousand_keys_pass_uniformity_and_entropy() {
    let mut byte_counts = [0u64; 256];
    let mut one_bits: u64 = 0;
    let total_keys = 10_000usize;
    let total_bytes = (total_keys * 32) as f64;

    for i in 0..total_keys {
        let mut wf = [0u8; 64];
        wf[..8].copy_from_slice(&(i as u64).to_be_bytes());
        let req = KeyDerivationRequest {
            security_tier: SecurityTier::T2Coastal,
            format: KeyFormat::RawSeed,
            tick_unix_sec: 1700000000 + i as i64,
            pulse_hash: [1u8; 32],
            quadkey: i as u64,
            wave_field_vector: wf,
            interactive_picks: &[],
            client_entropy: None,
            derivation_path: None,
            health_status: EntropyHealth::Healthy,
        };
        let env = derive_key_material(req, &mut OsRng).unwrap();
        let bytes = hex::decode(&env.secret_material).unwrap();
        for b in bytes {
            byte_counts[b as usize] += 1;
            one_bits += b.count_ones() as u64;
        }
    }

    // 1. Bit balance within 50% ± 1%
    let bit_ratio = one_bits as f64 / (total_bytes * 8.0);
    assert!(
        (0.49..=0.51).contains(&bit_ratio),
        "bit ratio out of range: {bit_ratio}"
    );

    // 2. Shannon entropy >= 7.98 bits/byte
    let shannon: f64 = byte_counts
        .iter()
        .filter(|&&c| c > 0)
        .map(|&c| {
            let p = c as f64 / total_bytes;
            -p * p.log2()
        })
        .sum();
    assert!(shannon >= 7.98, "shannon entropy too low: {shannon}");

    // 3. Chi-square for df=255 (critical value at p=0.01 is ~310.46)
    let expected = total_bytes / 256.0;
    let chi_sq: f64 = byte_counts
        .iter()
        .map(|&c| {
            let diff = c as f64 - expected;
            (diff * diff) / expected
        })
        .sum();
    assert!(chi_sq < 325.0, "chi-square failed uniformity: {chi_sq}");
}
```

- [ ] **Step 2: Run test to verify failure**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-crypto --test statistical`
Expected: FAIL with missing `hd.rs` and `kdf.rs`.

- [ ] **Step 3: Implement `crates/digitalterrakey-crypto/src/hd.rs` and `crates/digitalterrakey-crypto/src/kdf.rs`**

Create `crates/digitalterrakey-crypto/src/hd.rs`:
```rust
use crate::CryptoError;
use ed25519_dalek::SigningKey;
use hmac::{Hmac, Mac};
use k256::elliptic_curve::ops::Reduce;
use k256::elliptic_curve::sec1::ToEncodedPoint;
use k256::{PublicKey as SecpPublicKey, Scalar, SecretKey as SecpSecretKey, U256};
use sha2::Sha512;
use zeroize::Zeroize;

type HmacSha512 = Hmac<Sha512>;

const HARDENED_BIT: u32 = 0x8000_0000;

fn parse_path(path: &str) -> Result<Vec<(u32, bool)>, CryptoError> {
    let trimmed = path.trim();
    if trimmed == "m" || trimmed == "M" {
        return Ok(Vec::new());
    }
    let rest = trimmed
        .strip_prefix("m/")
        .or_else(|| trimmed.strip_prefix("M/"))
        .ok_or_else(|| CryptoError::InvalidDerivationPath(path.to_string()))?;

    let mut segments = Vec::new();
    for part in rest.split('/') {
        let (num_str, hardened) = if let Some(s) = part.strip_suffix('\'').or_else(|| part.strip_suffix('h')) {
            (s, true)
        } else {
            (part, false)
        };
        let index: u32 = num_str
            .parse()
            .map_err(|_| CryptoError::InvalidDerivationPath(path.to_string()))?;
        if index >= HARDENED_BIT {
            return Err(CryptoError::InvalidDerivationPath(path.to_string()));
        }
        segments.push((index, hardened));
    }
    Ok(segments)
}

pub fn derive_slip0010_ed25519(seed: &[u8], path: &str) -> Result<([u8; 32], [u8; 32]), CryptoError> {
    let segments = parse_path(path)?;
    let mut mac = HmacSha512::new_from_slice(b"ed25519 seed")
        .map_err(|e| CryptoError::KdfFailed(e.to_string()))?;
    mac.update(seed);
    let mut digest = mac.finalize().into_bytes();

    let mut key = [0u8; 32];
    let mut chain_code = [0u8; 32];
    key.copy_from_slice(&digest[..32]);
    chain_code.copy_from_slice(&digest[32..]);
    digest.zeroize();

    for (index, hardened) in segments {
        if !hardened {
            key.zeroize();
            chain_code.zeroize();
            return Err(CryptoError::InvalidDerivationPath(
                "SLIP-0010 Ed25519 requires hardened segments (e.g. m/44'/501'/0')".to_string(),
            ));
        }
        let mut child_mac = HmacSha512::new_from_slice(&chain_code)
            .map_err(|e| CryptoError::KdfFailed(e.to_string()))?;
        child_mac.update(&[0u8]);
        child_mac.update(&key);
        child_mac.update(&(index | HARDENED_BIT).to_be_bytes());
        let mut child_digest = child_mac.finalize().into_bytes();
        key.copy_from_slice(&child_digest[..32]);
        chain_code.copy_from_slice(&child_digest[32..]);
        child_digest.zeroize();
    }

    let signing = SigningKey::from_bytes(&key);
    let pub_key = signing.verifying_key().to_bytes();
    chain_code.zeroize();
    Ok((key, pub_key))
}

pub fn derive_bip32_secp256k1(seed: &[u8], path: &str) -> Result<([u8; 32], [u8; 33]), CryptoError> {
    let segments = parse_path(path)?;
    let mut mac = HmacSha512::new_from_slice(b"Bitcoin seed")
        .map_err(|e| CryptoError::KdfFailed(e.to_string()))?;
    mac.update(seed);
    let mut digest = mac.finalize().into_bytes();

    let mut key = [0u8; 32];
    let mut chain_code = [0u8; 32];
    key.copy_from_slice(&digest[..32]);
    chain_code.copy_from_slice(&digest[32..]);
    digest.zeroize();

    let mut secret = SecpSecretKey::from_slice(&key)
        .map_err(|e| CryptoError::KdfFailed(e.to_string()))?;

    for (index, hardened) in segments {
        let mut child_mac = HmacSha512::new_from_slice(&chain_code)
            .map_err(|e| CryptoError::KdfFailed(e.to_string()))?;
        if hardened {
            child_mac.update(&[0u8]);
            child_mac.update(&secret.to_bytes());
            child_mac.update(&(index | HARDENED_BIT).to_be_bytes());
        } else {
            let pub_point = SecpPublicKey::from(&secret.public_key()).to_encoded_point(true);
            child_mac.update(pub_point.as_bytes());
            child_mac.update(&index.to_be_bytes());
        }
        let mut child_digest = child_mac.finalize().into_bytes();
        let il_uint = U256::from_be_slice(&child_digest[..32]);
        let il_scalar = <Scalar as Reduce<U256>>::reduce(il_uint);
        if bool::from(il_scalar.is_zero()) {
            child_digest.zeroize();
            return Err(CryptoError::KdfFailed("derived zero scalar".into()));
        }
        let parent_scalar: Scalar = *secret.to_nonzero_scalar().as_ref();
        let child_scalar = parent_scalar + il_scalar;
        if bool::from(child_scalar.is_zero()) {
            child_digest.zeroize();
            return Err(CryptoError::KdfFailed("derived zero child key".into()));
        }
        secret = SecpSecretKey::from_slice(&child_scalar.to_bytes())
            .map_err(|e| CryptoError::KdfFailed(e.to_string()))?;
        chain_code.copy_from_slice(&child_digest[32..]);
        child_digest.zeroize();
    }

    let priv_bytes: [u8; 32] = secret.to_bytes().into();
    let pub_compressed = secret.public_key().to_encoded_point(true);
    let mut pub_arr = [0u8; 33];
    pub_arr.copy_from_slice(pub_compressed.as_bytes());
    key.zeroize();
    chain_code.zeroize();
    Ok((priv_bytes, pub_arr))
}
```

Create `crates/digitalterrakey-crypto/src/kdf.rs`:
```rust
use crate::{
    architect_v1_spec_sha256_hex, derive_bip32_secp256k1, derive_slip0010_ed25519, CryptoError,
};
use argon2::{Algorithm, Argon2, Params, Version};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use bip39::{Language, Mnemonic};
use digitalterrakey_domain::{
    DerivedKeyEnvelope, EntropyHealth, KeyFormat, SecurityTier, TwoCharFragment,
    ARCHITECT_DOMAIN_PREFIX, ARCHITECT_VERSION,
};
use ed25519_dalek::SigningKey;
use hkdf::Hkdf;
use k256::elliptic_curve::sec1::ToEncodedPoint;
use k256::SecretKey as SecpSecretKey;
use rand_core::{CryptoRng, RngCore};
use sha3::{Digest, Sha3_256, Sha3_384, Sha3_512};
use x25519_dalek::{PublicKey as X25519Public, StaticSecret};
use zeroize::{Zeroize, ZeroizeOnDrop};

#[derive(Zeroize, ZeroizeOnDrop)]
pub struct SecretBytes(pub Vec<u8>);

impl SecretBytes {
    pub fn as_slice(&self) -> &[u8] {
        &self.0
    }
}

pub fn compute_client_entropy(micro_trace: &[u8], client_rng_32: &[u8; 32]) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(format!("{ARCHITECT_DOMAIN_PREFIX}:CURSOR_ZOOM").as_bytes());
    hasher.update(&(micro_trace.len() as u64).to_be_bytes());
    hasher.update(micro_trace);
    hasher.update(client_rng_32);
    *hasher.finalize().as_bytes()
}

#[derive(Clone, Copy)]
pub struct KeyDerivationRequest<'a> {
    pub security_tier: SecurityTier,
    pub format: KeyFormat,
    pub tick_unix_sec: i64,
    pub pulse_hash: [u8; 32],
    pub quadkey: u64,
    pub wave_field_vector: [u8; 64],
    pub interactive_picks: &'a [TwoCharFragment],
    pub client_entropy: Option<[u8; 32]>,
    pub derivation_path: Option<&'a str>,
    pub health_status: EntropyHealth,
}

fn stretch_with_argon2(
    ikm: &[u8],
    salt: &[u8],
    m_cost_kib: u32,
    t_cost: u32,
    out_len: usize,
) -> Result<SecretBytes, CryptoError> {
    let params = Params::new(m_cost_kib, t_cost, 1, Some(out_len))
        .map_err(|e| CryptoError::KdfFailed(e.to_string()))?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut out = vec![0u8; out_len];
    argon
        .hash_password_into(ikm, salt, &mut out)
        .map_err(|e| CryptoError::KdfFailed(e.to_string()))?;
    Ok(SecretBytes(out))
}

fn expand_hkdf(prk_input: &[u8], salt: &[u8], info: &[u8], len: usize) -> Result<SecretBytes, CryptoError> {
    let hk = Hkdf::<Sha3_256>::new(Some(salt), prk_input);
    let mut okm = vec![0u8; len];
    hk.expand(info, &mut okm)
        .map_err(|e| CryptoError::KdfFailed(e.to_string()))?;
    Ok(SecretBytes(okm))
}

pub fn derive_key_material(
    req: KeyDerivationRequest<'_>,
    rng: &mut (impl CryptoRng + RngCore),
) -> Result<DerivedKeyEnvelope, CryptoError> {
    let tier_len = req.security_tier.output_len_bytes();
    let mut os_bytes = SecretBytes(vec![0u8; tier_len]);
    rng.fill_bytes(&mut os_bytes.0);

    let mut mix = blake3::Hasher::new();
    mix.update(format!("{ARCHITECT_DOMAIN_PREFIX}:MASTER_MIX").as_bytes());
    mix.update(ARCHITECT_VERSION.as_bytes());
    mix.update(req.security_tier.tier_id().as_bytes());
    mix.update(&req.wave_field_vector);
    mix.update(&(req.interactive_picks.len() as u32).to_be_bytes());
    for p in req.interactive_picks {
        mix.update(p.as_str().as_bytes());
    }
    if let Some(ce) = &req.client_entropy {
        mix.update(&[1u8]);
        mix.update(ce);
    } else {
        mix.update(&[0u8]);
    }
    mix.update(os_bytes.as_slice());

    let mut xof_buf = SecretBytes(vec![0u8; tier_len]);
    mix.finalize_xof().fill(&mut xof_buf.0);

    let mut salt = Vec::with_capacity(40);
    salt.extend_from_slice(&req.pulse_hash);
    salt.extend_from_slice(&req.quadkey.to_be_bytes());

    let master_seed: SecretBytes = match req.security_tier {
        SecurityTier::T1Orbit => expand_hkdf(
            xof_buf.as_slice(),
            &salt,
            format!("{ARCHITECT_DOMAIN_PREFIX}:T1_ORBIT").as_bytes(),
            16,
        )?,
        SecurityTier::T2Coastal => {
            let mut s3 = Sha3_256::new();
            s3.update(xof_buf.as_slice());
            let mut d: [u8; 32] = s3.finalize().into();
            let res = expand_hkdf(
                &d,
                &salt,
                format!("{ARCHITECT_DOMAIN_PREFIX}:T2_COASTAL").as_bytes(),
                32,
            )?;
            d.zeroize();
            res
        }
        SecurityTier::T3Reef => {
            let mut s3 = Sha3_384::new();
            s3.update(xof_buf.as_slice());
            let mut d: [u8; 48] = s3.finalize().into();
            let stretched = stretch_with_argon2(&d, &salt, 16_384, 2, 48)?;
            d.zeroize();
            expand_hkdf(
                stretched.as_slice(),
                &salt,
                format!("{ARCHITECT_DOMAIN_PREFIX}:T3_REEF").as_bytes(),
                48,
            )?
        }
        SecurityTier::T4FaceToFace => {
            let mut s3 = Sha3_512::new();
            s3.update(xof_buf.as_slice());
            let mut d: [u8; 64] = s3.finalize().into();
            let stretched = stretch_with_argon2(&d, &salt, 65_536, 3, 64)?;
            d.zeroize();
            expand_hkdf(
                stretched.as_slice(),
                &salt,
                format!("{ARCHITECT_DOMAIN_PREFIX}:T4_FACE_TO_FACE").as_bytes(),
                64,
            )?
        }
    };

    let (secret_material, secret_base64url, public_key_hex, output_bits, used_path) =
        match req.format {
            KeyFormat::RawSeed => {
                let raw = expand_hkdf(
                    master_seed.as_slice(),
                    &salt,
                    format!("{ARCHITECT_DOMAIN_PREFIX}:FMT:RAW_SEED").as_bytes(),
                    tier_len,
                )?;
                (
                    hex::encode(raw.as_slice()),
                    Some(URL_SAFE_NO_PAD.encode(raw.as_slice())),
                    None,
                    tier_len * 8,
                    None,
                )
            }
            KeyFormat::Bip39 => {
                let ent_len = if req.security_tier == SecurityTier::T1Orbit { 16 } else { 32 };
                let ent = expand_hkdf(
                    master_seed.as_slice(),
                    &salt,
                    format!("{ARCHITECT_DOMAIN_PREFIX}:FMT:BIP39").as_bytes(),
                    ent_len,
                )?;
                let mnemonic = Mnemonic::from_entropy_in(Language::English, ent.as_slice())
                    .map_err(|e| CryptoError::KdfFailed(e.to_string()))?;
                (mnemonic.to_string(), None, None, ent_len * 8, None)
            }
            KeyFormat::Ed25519 => {
                let hd_seed = expand_hkdf(
                    master_seed.as_slice(),
                    &salt,
                    format!("{ARCHITECT_DOMAIN_PREFIX}:FMT:ED25519").as_bytes(),
                    32,
                )?;
                let (mut sk, pk, p_used) = if let Some(path) = req.derivation_path {
                    let (sk, pk) = derive_slip0010_ed25519(hd_seed.as_slice(), path)?;
                    (sk, pk, Some(path.to_string()))
                } else {
                    let arr: [u8; 32] = hd_seed.as_slice().try_into().expect("32 bytes");
                    let signing = SigningKey::from_bytes(&arr);
                    (arr, signing.verifying_key().to_bytes(), None)
                };
                let sk_hex = hex::encode(sk);
                sk.zeroize();
                (sk_hex, None, Some(hex::encode(pk)), 256, p_used)
            }
            KeyFormat::Secp256k1 => {
                let hd_seed = expand_hkdf(
                    master_seed.as_slice(),
                    &salt,
                    format!("{ARCHITECT_DOMAIN_PREFIX}:FMT:SECP256K1").as_bytes(),
                    32,
                )?;
                let (mut sk, pk, p_used) = if let Some(path) = req.derivation_path {
                    let (sk, pk) = derive_bip32_secp256k1(hd_seed.as_slice(), path)?;
                    (sk, pk, Some(path.to_string()))
                } else {
                    let secret = SecpSecretKey::from_slice(hd_seed.as_slice())
                        .map_err(|e| CryptoError::KdfFailed(e.to_string()))?;
                    let mut pk_arr = [0u8; 33];
                    pk_arr.copy_from_slice(secret.public_key().to_encoded_point(true).as_bytes());
                    (secret.to_bytes().into(), pk_arr, None)
                };
                let sk_hex = hex::encode(sk);
                sk.zeroize();
                (sk_hex, None, Some(hex::encode(pk)), 256, p_used)
            }
            KeyFormat::X25519 => {
                let raw = expand_hkdf(
                    master_seed.as_slice(),
                    &salt,
                    format!("{ARCHITECT_DOMAIN_PREFIX}:FMT:X25519").as_bytes(),
                    32,
                )?;
                let mut arr: [u8; 32] = raw.as_slice().try_into().expect("32 bytes");
                let static_sk = StaticSecret::from(arr);
                let pk = X25519Public::from(&static_sk);
                let sk_hex = hex::encode(static_sk.to_bytes());
                arr.zeroize();
                (sk_hex, None, Some(hex::encode(pk.to_bytes())), 256, None)
            }
            KeyFormat::SymmetricAead => {
                let raw = expand_hkdf(
                    master_seed.as_slice(),
                    &salt,
                    format!("{ARCHITECT_DOMAIN_PREFIX}:FMT:SYMMETRIC_AEAD").as_bytes(),
                    32,
                )?;
                (
                    hex::encode(raw.as_slice()),
                    Some(URL_SAFE_NO_PAD.encode(raw.as_slice())),
                    None,
                    256,
                    None,
                )
            }
        };

    Ok(DerivedKeyEnvelope {
        architect_version: ARCHITECT_VERSION.to_string(),
        spec_sha256: architect_v1_spec_sha256_hex(),
        security_tier: req.security_tier,
        format: req.format,
        tick_unix_sec: req.tick_unix_sec,
        health_status: req.health_status,
        output_bits,
        derivation_path: used_path,
        public_key_hex,
        secret_material,
        secret_base64url,
    })
}
```

- [ ] **Step 4: Run tests (including 10,000-key statistical randomness suite) and WASM check**

Run:
```bash
export PATH="$HOME/.cargo/bin:$PATH"
cargo test -p digitalterrakey-crypto --release
cargo check --target wasm32-unknown-unknown -p digitalterrakey-crypto
```
Expected: All unit + official SLIP-0010/BIP-32 + 10,000-sample statistical tests PASS, and `wasm32-unknown-unknown` compiles cleanly.

- [ ] **Step 5: Commit Task 3**

```bash
git add -- crates/digitalterrakey-crypto/src/lib.rs crates/digitalterrakey-crypto/src/hd.rs crates/digitalterrakey-crypto/src/kdf.rs crates/digitalterrakey-crypto/tests/statistical.rs
git commit -m "feat(crypto): add zoom-scaled KDF tiers, Argon2id, BIP-39/BIP-32/SLIP-0010, and statistical tests"
```

---

### Task 4: `digitalterrakey-wave` — `Quadkey` (`z=0..=30`), Expanding `1 Hz` Geodesic Waves, `60 s` Tide Buffer, `EntropyHealth` & `sample_field`

**Files:**
- Modify: `Cargo.toml` (add `"crates/digitalterrakey-wave"` to `workspace.members`)
- Create: `crates/digitalterrakey-wave/Cargo.toml`
- Create: `crates/digitalterrakey-wave/src/lib.rs`
- Create: `crates/digitalterrakey-wave/src/geo.rs`
- Create: `crates/digitalterrakey-wave/src/engine.rs`

**Interfaces:**
- Consumes: `digitalterrakey_domain::{BioPulseTickEvent, BuoyOrigin, BuoyTelemetry, BuoyTickState, EntropyHealth, SpatialPointZoom, TideEvent, TwoCharFragment, WaveFront, ARCHITECT_DOMAIN_PREFIX}`, `digitalterrakey_crypto::{compute_buoy_root, compute_tide_batch_hash, extract_two_char_from_digest}`
- Produces:
  - `digitalterrakey_wave::encode_quadkey(lat: f64, lon: f64, zoom: f64) -> u64`
  - `digitalterrakey_wave::haversine_km(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64`
  - `digitalterrakey_wave::TickOutput { pub tick_unix_sec: i64, pub buoys: Vec<BuoyTickState>, pub active_waves: Vec<WaveFront>, pub bio_events: Vec<BioPulseTickEvent>, pub maritime_events: Vec<LighthouseDropEvent>, pub tide_batch_hash: [u8; 32], pub tide_count: u32, pub bio_count: u32, pub maritime_count: u32, pub health_status: EntropyHealth }`
  - `digitalterrakey_wave::WaveEngine::new(buoys: Vec<BuoyOrigin>) -> Self` with:
    - `.upsert_buoy_telemetry(&mut self, telemetry: BuoyTelemetry)`
    - `.push_tide_event(&mut self, event: TideEvent)`
    - `.push_bio_event(&mut self, event: BioPulseTickEvent)`
    - `.push_maritime_event(&mut self, event: LighthouseDropEvent)`
    - `.set_os_rng_ok(&mut self, ok: bool)`
    - `.advance_tick(&mut self, tick_unix_sec: i64, prev_pulse_hash: [u8; 32]) -> TickOutput`
    - `.sample_field(&self, point: SpatialPointZoom) -> (u64, [u8; 64])`
    - `.current_health(&self) -> EntropyHealth`
    - `.buoy_states(&self) -> Vec<BuoyTickState>`
    - `.buoy_fragment(&self, buoy_id: &str) -> Option<TwoCharFragment>`

- [ ] **Step 1: Add `crates/digitalterrakey-wave` to root `Cargo.toml` and create `crates/digitalterrakey-wave/Cargo.toml`**

Modify `Cargo.toml` `members`:
```toml
members = [
    "crates/digitalterrakey-domain",
    "crates/digitalterrakey-crypto",
    "crates/digitalterrakey-wave",
]
```

Create `crates/digitalterrakey-wave/Cargo.toml`:
```toml
[package]
name = "digitalterrakey-wave"
version.workspace = true
edition.workspace = true

[dependencies]
digitalterrakey-domain = { path = "../digitalterrakey-domain", default-features = false }
digitalterrakey-crypto = { path = "../digitalterrakey-crypto" }
blake3.workspace = true
hex.workspace = true
sha3.workspace = true

[target.'cfg(target_arch = "wasm32")'.dependencies]
getrandom.workspace = true
```

- [ ] **Step 2: Write failing tests in `crates/digitalterrakey-wave/src/lib.rs`**

Create `crates/digitalterrakey-wave/src/lib.rs`:
```rust
pub mod engine;
pub mod geo;

pub use engine::*;
pub use geo::*;

#[cfg(test)]
mod tests {
    use super::*;
    use digitalterrakey_domain::*;

    fn sample_buoys() -> Vec<BuoyOrigin> {
        vec![
            BuoyOrigin { buoy_id: "B1".into(), name: "Pacific".into(), source_kind: BuoySourceKind::NoaaNdbc, lat: 20.65, lon: -105.22 },
            BuoyOrigin { buoy_id: "B2".into(), name: "Atlantic".into(), source_kind: BuoySourceKind::NoaaNdbc, lat: 25.76, lon: -80.19 },
            BuoyOrigin { buoy_id: "B3".into(), name: "Europe".into(), source_kind: BuoySourceKind::OpenMeteo, lat: 40.41, lon: -3.70 },
        ]
    }

    #[test]
    fn quadkey_distinguishes_face_to_face_millimeter_shifts() {
        let q1 = encode_quadkey(20.6597000, -103.3496000, 28.0);
        let q2 = encode_quadkey(20.6597020, -103.3496000, 28.0);
        assert_ne!(q1, q2, "face-to-face zoom must differentiate ~20 cm steps");
    }

    #[test]
    fn expanding_wave_updates_buoy_digits_and_avalanche_on_micro_shift() {
        let mut engine = WaveEngine::new(sample_buoys());
        let now_ms = 1_700_000_000_000_i64;
        for id in ["B1", "B2", "B3"] {
            engine.upsert_buoy_telemetry(BuoyTelemetry {
                buoy_id: id.into(),
                observed_at_ms: now_ms,
                wave_height_m: Some(1.4),
                dominant_period_s: Some(8.0),
                tide_level_m: None,
                pressure_hpa: Some(1013.2),
                wind_speed_mps: Some(5.5),
                temperature_c: Some(24.0),
                raw_payload_bytes: format!("raw-{id}").into_bytes(),
            });
        }
        // Push 64 diverse 2-char fragments so engine becomes Healthy
        for i in 0..64u8 {
            let d = char::from(b'0' + (i % 10));
            let a = char::from(b'a' + ((i / 10) % 6));
            engine.push_tide_event(TideEvent {
                source_kind: TideSourceKind::Gdelt,
                source_id: format!("gdelt-{i}"),
                lat: Some(20.0),
                lon: Some(-103.0),
                fetched_at_ns: (now_ms as u64) * 1_000_000 + i as u64,
                fragment: TwoCharFragment::new(d, a).unwrap(),
            });
        }

        let tick1 = engine.advance_tick(1_700_000_001, [1u8; 32]);
        assert_eq!(tick1.health_status, EntropyHealth::Healthy);
        assert!(!tick1.active_waves.is_empty());

        let (q1, v1) = engine.sample_field(SpatialPointZoom::new(20.6597000, -103.3496000, 25.0).unwrap());
        let (q2, v2) = engine.sample_field(SpatialPointZoom::new(20.6597001, -103.3496000, 25.0).unwrap());
        assert_ne!(v1, v2);
        let diff_bits: u32 = v1.iter().zip(v2.iter()).map(|(a, b)| (a ^ b).count_ones()).sum();
        assert!(diff_bits >= 200 && diff_bits <= 312, "avalanche expected ~256/512 bits, got {diff_bits} (q1={q1}, q2={q2})");
    }

    #[test]
    fn health_transitions_to_halted_after_120s_without_sources() {
        let mut engine = WaveEngine::new(sample_buoys());
        let out_initial = engine.advance_tick(1_700_000_001, [0u8; 32]);
        assert_eq!(out_initial.health_status, EntropyHealth::Degraded);
        let out_stale = engine.advance_tick(1_700_000_130, [0u8; 32]);
        assert_eq!(out_stale.health_status, EntropyHealth::Halted);
    }
}
```

- [ ] **Step 3: Run test to verify failure**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-wave`
Expected: FAIL with missing `geo.rs` and `engine.rs`.

- [ ] **Step 4: Implement `crates/digitalterrakey-wave/src/geo.rs` and `crates/digitalterrakey-wave/src/engine.rs`**

Create `crates/digitalterrakey-wave/src/geo.rs`:
```rust
const EARTH_RADIUS_KM: f64 = 6371.0088;

pub fn haversine_km(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let d_lat = (lat2 - lat1).to_radians();
    let d_lon = (lon2 - lon1).to_radians();
    let lat1_r = lat1.to_radians();
    let lat2_r = lat2.to_radians();
    let a = (d_lat / 2.0).sin().powi(2)
        + lat1_r.cos() * lat2_r.cos() * (d_lon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).max(0.0).sqrt());
    EARTH_RADIUS_KM * c
}

/// Encodes (lat, lon, zoom) into a 60-bit Morton Quadkey supporting zoom 0..=30.
pub fn encode_quadkey(lat: f64, lon: f64, zoom: f64) -> u64 {
    let level = zoom.floor().clamp(0.0, 30.0) as u32;
    if level == 0 {
        return 0;
    }
    let clamped_lat = lat.clamp(-85.05112878, 85.05112878);
    let x_norm = ((lon + 180.0) / 360.0).clamp(0.0, 0.999_999_999_999);
    let sin_lat = clamped_lat.to_radians().sin();
    let y_norm = (0.5 - ((1.0 + sin_lat) / (1.0 - sin_lat)).ln() / (4.0 * std::f64::consts::PI))
        .clamp(0.0, 0.999_999_999_999);

    let scale = (1u64 << level) as f64;
    let tx = (x_norm * scale) as u32;
    let ty = (y_norm * scale) as u32;

    let mut quadkey: u64 = 0;
    for bit in (0..level).rev() {
        let bx = ((tx >> bit) & 1) as u64;
        let by = ((ty >> bit) & 1) as u64;
        quadkey = (quadkey << 2) | (by << 1) | bx;
    }
    quadkey
}
```

Create `crates/digitalterrakey-wave/src/engine.rs`:
```rust
use crate::{encode_quadkey, haversine_km};
use digitalterrakey_crypto::{
    compute_buoy_root, compute_tide_batch_hash, extract_two_char_from_digest,
};
use digitalterrakey_domain::{
    BioPulseTickEvent, BuoyOrigin, BuoyTelemetry, BuoyTickState, EntropyHealth, KrakenAlert,
    LighthouseDropEvent, SpatialPointZoom, TideEvent, TwoCharFragment, WaveFront,
    ARCHITECT_DOMAIN_PREFIX,
};
use sha3::{Digest, Sha3_256};
use std::collections::{BTreeMap, HashSet, VecDeque};

const WAVE_SPEED_KM_S: f64 = 1500.0;
const WAVE_BANDWIDTH_KM: f64 = 900.0;
const WAVE_LIFETIME_SEC: i64 = 12;
const RING_WINDOW_SEC: i64 = 60;
const RING_MAX_ITEMS: usize = 4096;
const BUOY_FRESH_MS: i64 = 30 * 60 * 1000;
const HALT_TIMEOUT_SEC: i64 = 120;

#[derive(Debug, Clone)]
struct TimedFragment {
    tick_unix_sec: i64,
    fragment: TwoCharFragment,
}

#[derive(Debug, Clone)]
pub struct TickOutput {
    pub tick_unix_sec: i64,
    pub buoys: Vec<BuoyTickState>,
    pub active_waves: Vec<WaveFront>,
    pub bio_events: Vec<BioPulseTickEvent>,
    pub maritime_events: Vec<LighthouseDropEvent>,
    pub kraken_alerts: Vec<KrakenAlert>,
    pub tide_batch_hash: [u8; 32],
    pub tide_count: u32,
    pub bio_count: u32,
    pub maritime_count: u32,
    pub health_status: EntropyHealth,
}

pub struct WaveEngine {
    buoys: BTreeMap<String, BuoyTickState>,
    pending_tide: Vec<TideEvent>,
    pending_bio: Vec<BioPulseTickEvent>,
    pending_maritime: Vec<LighthouseDropEvent>,
    pending_kraken: Vec<KrakenAlert>,
    tide_ring: VecDeque<TimedFragment>,
    recent_bio: VecDeque<(i64, BioPulseTickEvent)>,
    active_waves: Vec<WaveFront>,
    os_rng_ok: bool,
    started_tick: Option<i64>,
    last_any_input_tick: Option<i64>,
    last_tick: i64,
    last_health: EntropyHealth,
}

impl WaveEngine {
    pub fn new(origins: Vec<BuoyOrigin>) -> Self {
        let mut buoys = BTreeMap::new();
        for o in origins {
            let init_root = compute_buoy_root(&o.buoy_id, 0, o.name.as_bytes());
            let frag = extract_two_char_from_digest(&init_root);
            buoys.insert(
                o.buoy_id.clone(),
                BuoyTickState {
                    buoy_id: o.buoy_id,
                    name: o.name,
                    source_kind: o.source_kind,
                    lat: o.lat,
                    lon: o.lon,
                    root_hex: hex::encode(init_root),
                    current_fragment: frag,
                    last_observed_at_ms: 0,
                },
            );
        }
        Self {
            buoys,
            pending_tide: Vec::new(),
            pending_bio: Vec::new(),
            pending_maritime: Vec::new(),
            pending_kraken: Vec::new(),
            tide_ring: VecDeque::with_capacity(RING_MAX_ITEMS),
            recent_bio: VecDeque::with_capacity(512),
            active_waves: Vec::new(),
            os_rng_ok: true,
            started_tick: None,
            last_any_input_tick: None,
            last_tick: 0,
            last_health: EntropyHealth::Degraded,
        }
    }

    pub fn set_os_rng_ok(&mut self, ok: bool) {
        self.os_rng_ok = ok;
    }

    pub fn upsert_buoy_telemetry(&mut self, telemetry: BuoyTelemetry) {
        let root = compute_buoy_root(
            &telemetry.buoy_id,
            telemetry.observed_at_ms,
            &telemetry.raw_payload_bytes,
        );
        if let Some(state) = self.buoys.get_mut(&telemetry.buoy_id) {
            state.root_hex = hex::encode(root);
            state.last_observed_at_ms = telemetry.observed_at_ms;
            self.last_any_input_tick = Some(telemetry.observed_at_ms / 1000);
        }
    }

    pub fn push_tide_event(&mut self, event: TideEvent) {
        if self.pending_tide.len() >= RING_MAX_ITEMS {
            self.pending_tide.remove(0);
        }
        self.pending_tide.push(event);
    }

    pub fn push_bio_event(&mut self, event: BioPulseTickEvent) {
        if self.pending_bio.len() >= 1024 {
            self.pending_bio.remove(0);
        }
        self.pending_bio.push(event);
    }

    pub fn push_maritime_event(&mut self, event: LighthouseDropEvent) {
        if self.pending_maritime.len() >= 1024 {
            self.pending_maritime.remove(0);
        }
        self.pending_maritime.push(event);
    }

    pub fn push_kraken_alert(&mut self, alert: KrakenAlert) {
        if self.pending_kraken.len() >= 256 {
            self.pending_kraken.remove(0);
        }
        self.pending_kraken.push(alert);
    }

    pub fn advance_tick(&mut self, tick_unix_sec: i64, prev_pulse_hash: [u8; 32]) -> TickOutput {
        if self.started_tick.is_none() {
            self.started_tick = Some(tick_unix_sec);
        }
        self.last_tick = tick_unix_sec;

        let tick_tide: Vec<TideEvent> = std::mem::take(&mut self.pending_tide);
        let tick_bio: Vec<BioPulseTickEvent> = std::mem::take(&mut self.pending_bio);
        let tick_maritime: Vec<LighthouseDropEvent> = std::mem::take(&mut self.pending_maritime);
        let tick_kraken: Vec<KrakenAlert> = std::mem::take(&mut self.pending_kraken);

        if !tick_tide.is_empty() || !tick_bio.is_empty() || !tick_maritime.is_empty() || !tick_kraken.is_empty() {
            self.last_any_input_tick = Some(tick_unix_sec);
        }

        for ev in &tick_tide {
            if self.tide_ring.len() >= RING_MAX_ITEMS {
                self.tide_ring.pop_front();
            }
            self.tide_ring.push_back(TimedFragment {
                tick_unix_sec,
                fragment: ev.fragment.clone(),
            });
        }
        for ev in &tick_bio {
            if self.recent_bio.len() >= 512 {
                self.recent_bio.pop_front();
            }
            self.recent_bio.push_back((tick_unix_sec, ev.clone()));
            if self.tide_ring.len() >= RING_MAX_ITEMS {
                self.tide_ring.pop_front();
            }
            self.tide_ring.push_back(TimedFragment {
                tick_unix_sec,
                fragment: ev.fragment.clone(),
            });
        }
        for ev in &tick_maritime {
            if self.tide_ring.len() >= RING_MAX_ITEMS {
                self.tide_ring.pop_front();
            }
            self.tide_ring.push_back(TimedFragment {
                tick_unix_sec,
                fragment: ev.fragment.clone(),
            });
        }
        for alert in &tick_kraken {
            if self.tide_ring.len() >= RING_MAX_ITEMS {
                self.tide_ring.pop_front();
            }
            self.tide_ring.push_back(TimedFragment {
                tick_unix_sec,
                fragment: alert.fragment.clone(),
            });
        }

        // Expire fragments older than 60s
        while let Some(front) = self.tide_ring.front() {
            if tick_unix_sec - front.tick_unix_sec > RING_WINDOW_SEC {
                self.tide_ring.pop_front();
            } else {
                break;
            }
        }
        while let Some((ts, _)) = self.recent_bio.front() {
            if tick_unix_sec - *ts > RING_WINDOW_SEC {
                self.recent_bio.pop_front();
            } else {
                break;
            }
        }

        // Advance existing waves and retire expired ones
        self.active_waves.retain_mut(|w| {
            let age = tick_unix_sec - w.born_tick_unix_sec;
            if age > WAVE_LIFETIME_SEC {
                false
            } else {
                w.radius_km = (age.max(0) as f64) * w.speed_km_per_sec;
                true
            }
        });

        // Spawn new expanding wave from an active buoy selected by prev_pulse_hash + tick
        if !self.buoys.is_empty() {
            let keys: Vec<String> = self.buoys.keys().cloned().collect();
            let selector = u64::from_be_bytes(prev_pulse_hash[..8].try_into().expect("8 bytes"))
                .wrapping_add(tick_unix_sec as u64) as usize;
            let origin_id = &keys[selector % keys.len()];
            let origin = &self.buoys[origin_id];
            let seed_frag = tick_tide
                .first()
                .map(|e| e.fragment.clone())
                .or_else(|| tick_bio.first().map(|e| e.fragment.clone()))
                .unwrap_or_else(|| origin.current_fragment.clone());

            self.active_waves.push(WaveFront {
                wave_id: format!("w-{tick_unix_sec}-{origin_id}"),
                origin_buoy_id: origin.buoy_id.clone(),
                origin_lat: origin.lat,
                origin_lon: origin.lon,
                born_tick_unix_sec: tick_unix_sec,
                radius_km: 0.0,
                speed_km_per_sec: WAVE_SPEED_KM_S,
                bandwidth_km: WAVE_BANDWIDTH_KM,
                seed_fragment: seed_frag,
            });
        }

        // Spawn expanding waves from every Lighthouse that received a vessel/customs drop this tick
        for drop_ev in tick_maritime.iter().take(4) {
            self.active_waves.push(WaveFront {
                wave_id: format!("lh-{tick_unix_sec}-{}", drop_ev.lighthouse_id),
                origin_buoy_id: drop_ev.lighthouse_id.clone(),
                origin_lat: drop_ev.lat,
                origin_lon: drop_ev.lon,
                born_tick_unix_sec: tick_unix_sec,
                radius_km: 0.0,
                speed_km_per_sec: WAVE_SPEED_KM_S,
                bandwidth_km: WAVE_BANDWIDTH_KM,
                seed_fragment: drop_ev.fragment.clone(),
            });
        }

        // Update each buoy's live 2-char fragment whenever an expanding wave sweeps across it
        let tide_frags: Vec<TwoCharFragment> = tick_tide.iter().map(|e| e.fragment.clone()).collect();
        let bio_frags: Vec<TwoCharFragment> = tick_bio.iter().map(|e| e.fragment.clone()).collect();
        let maritime_frags: Vec<TwoCharFragment> = tick_maritime.iter().map(|e| e.fragment.clone()).collect();
        let tide_batch_hash = compute_tide_batch_hash(&tide_frags, &bio_frags, &maritime_frags);

        for buoy in self.buoys.values_mut() {
            let mut h = Sha3_256::new();
            h.update(format!("{ARCHITECT_DOMAIN_PREFIX}:BUOY_TICK").as_bytes());
            h.update(buoy.root_hex.as_bytes());
            h.update(&tick_unix_sec.to_be_bytes());
            h.update(&prev_pulse_hash);
            h.update(&tide_batch_hash);
            for w in &self.active_waves {
                let d = haversine_km(buoy.lat, buoy.lon, w.origin_lat, w.origin_lon);
                if (d - w.radius_km).abs() <= w.bandwidth_km {
                    h.update(w.wave_id.as_bytes());
                    h.update(w.seed_fragment.as_str().as_bytes());
                }
            }
            let digest: [u8; 32] = h.finalize().into();
            buoy.current_fragment = extract_two_char_from_digest(&digest);
        }

        // Evaluate EntropyHealth
        let now_ms = tick_unix_sec * 1000;
        let fresh_buoys = self
            .buoys
            .values()
            .filter(|b| b.last_observed_at_ms > 0 && (now_ms - b.last_observed_at_ms) <= BUOY_FRESH_MS)
            .count();
        let unique_pairs: HashSet<&str> = self.tide_ring.iter().map(|f| f.fragment.as_str()).collect();
        let last_seen = self.last_any_input_tick.unwrap_or_else(|| self.started_tick.unwrap_or(tick_unix_sec));
        let silent_sec = tick_unix_sec - last_seen;

        let health = if !self.os_rng_ok
            || (fresh_buoys == 0 && self.tide_ring.is_empty() && silent_sec > HALT_TIMEOUT_SEC)
        {
            EntropyHealth::Halted
        } else if fresh_buoys >= 3 && self.tide_ring.len() >= 64 && unique_pairs.len() >= 16 {
            EntropyHealth::Healthy
        } else {
            EntropyHealth::Degraded
        };
        self.last_health = health;

        TickOutput {
            tick_unix_sec,
            buoys: self.buoys.values().cloned().collect(),
            active_waves: self.active_waves.clone(),
            bio_events: tick_bio,
            maritime_events: tick_maritime,
            kraken_alerts: tick_kraken,
            tide_batch_hash,
            tide_count: tide_frags.len() as u32,
            bio_count: bio_frags.len() as u32,
            maritime_count: maritime_frags.len() as u32,
            health_status: health,
        }
    }

    pub fn sample_field(&self, point: SpatialPointZoom) -> (u64, [u8; 64]) {
        let quadkey = encode_quadkey(point.lat, point.lon, point.zoom);
        let mut hasher = blake3::Hasher::new();
        hasher.update(format!("{ARCHITECT_DOMAIN_PREFIX}:WAVE_FIELD").as_bytes());
        hasher.update(&self.last_tick.to_be_bytes());
        hasher.update(&quadkey.to_be_bytes());
        hasher.update(&point.lat.to_bits().to_be_bytes());
        hasher.update(&point.lon.to_bits().to_be_bytes());
        hasher.update(&point.zoom.to_bits().to_be_bytes());

        // Sort buoys by geodesic distance to point and mix nearest 8
        let mut by_dist: Vec<(f64, &BuoyTickState)> = self
            .buoys
            .values()
            .map(|b| (haversine_km(point.lat, point.lon, b.lat, b.lon), b))
            .collect();
        by_dist.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (dist, b) in by_dist.into_iter().take(8) {
            hasher.update(b.buoy_id.as_bytes());
            hasher.update(b.current_fragment.as_str().as_bytes());
            hasher.update(&dist.to_bits().to_be_bytes());
        }

        // Mix active expanding wave fronts intersecting point
        for w in &self.active_waves {
            let d = haversine_km(point.lat, point.lon, w.origin_lat, w.origin_lon);
            let phase = d - w.radius_km;
            if phase.abs() <= w.bandwidth_km * 2.0 {
                hasher.update(w.wave_id.as_bytes());
                hasher.update(w.seed_fragment.as_str().as_bytes());
                hasher.update(&phase.to_bits().to_be_bytes());
            }
        }

        // Mix rolling 60s digital tide & FaceCheck bio-heartbeats
        for tf in &self.tide_ring {
            hasher.update(tf.fragment.as_str().as_bytes());
        }
        for (_, bio) in &self.recent_bio {
            hasher.update(bio.fish_id.as_bytes());
            hasher.update(bio.fragment.as_str().as_bytes());
        }

        let mut out = [0u8; 64];
        hasher.finalize_xof().fill(&mut out);
        (quadkey, out)
    }

    pub fn current_health(&self) -> EntropyHealth {
        self.last_health
    }

    pub fn buoy_states(&self) -> Vec<BuoyTickState> {
        self.buoys.values().cloned().collect()
    }

    pub fn buoy_fragment(&self, buoy_id: &str) -> Option<TwoCharFragment> {
        self.buoys.get(buoy_id).map(|b| b.current_fragment.clone())
    }
}
```

- [ ] **Step 5: Run tests and WASM check**

Run:
```bash
export PATH="$HOME/.cargo/bin:$PATH"
cargo test -p digitalterrakey-wave
cargo check --target wasm32-unknown-unknown -p digitalterrakey-wave
```
Expected: All tests PASS and `wasm32-unknown-unknown` compiles cleanly.

- [ ] **Step 6: Commit Task 4**

```bash
git add -- Cargo.toml crates/digitalterrakey-wave/Cargo.toml crates/digitalterrakey-wave/src/lib.rs crates/digitalterrakey-wave/src/geo.rs crates/digitalterrakey-wave/src/engine.rs
git commit -m "feat(wave): add 1Hz expanding geodesic wave engine, z=30 quadkey, and entropy health evaluator"
```

---

### Task 5: `digitalterrakey-ingestors` Part 1 — Circuit Breaker & Physical Buoy Connectors (NOAA NDBC/BuoyCAM, NOAA CO-OPS, Open-Meteo, USGS)

**Files:**
- Modify: `Cargo.toml` (add `"crates/digitalterrakey-ingestors"` to `workspace.members`)
- Create: `crates/digitalterrakey-ingestors/Cargo.toml`
- Create: `crates/digitalterrakey-ingestors/src/lib.rs`
- Create: `crates/digitalterrakey-ingestors/src/circuit.rs`
- Create: `crates/digitalterrakey-ingestors/src/buoys.rs`

**Interfaces:**
- Consumes: `digitalterrakey_domain::{BuoyOrigin, BuoySourceKind, BuoyTelemetry, TideEvent, BioPulseTickEvent}`, `digitalterrakey_crypto::{compute_tide_event_fragment, compute_bio_heartbeat_fragment}`
- Produces:
  - `digitalterrakey_ingestors::IngestMessage` (`Buoy(BuoyTelemetry)`, `Tide(TideEvent)`, `Bio(BioPulseTickEvent)`, `Maritime(LighthouseDropEvent)`)
  - `digitalterrakey_ingestors::ConnectorStatus` (`Healthy`, `Degraded`, `CircuitOpen`)
  - `digitalterrakey_ingestors::CircuitBreaker::new(max_failures: u32, cooldown_secs: u64)` with `.allow_request(now_sec: u64) -> bool`, `.record_success()`, `.record_failure(now_sec: u64)`, `.status() -> ConnectorStatus`, `.backoff_secs() -> u64`
  - `digitalterrakey_ingestors::seed_default_buoys() -> Vec<BuoyOrigin>`
  - `digitalterrakey_ingestors::parse_ndbc_realtime(buoy_id: &str, body: &str, observed_at_ms: i64) -> Option<BuoyTelemetry>`
  - `digitalterrakey_ingestors::fetch_ndbc_buoy(client: &reqwest::Client, url: &str, buoy_id: &str) -> Result<BuoyTelemetry, String>`
  - `digitalterrakey_ingestors::fetch_coops_tide(client: &reqwest::Client, url: &str, buoy_id: &str) -> Result<BuoyTelemetry, String>`
  - `digitalterrakey_ingestors::fetch_open_meteo(client: &reqwest::Client, url: &str, buoy_id: &str) -> Result<BuoyTelemetry, String>`
  - `digitalterrakey_ingestors::fetch_usgs_seismic(client: &reqwest::Client, url: &str, buoy_id: &str) -> Result<BuoyTelemetry, String>`

- [ ] **Step 1: Add `crates/digitalterrakey-ingestors` to root `Cargo.toml` and create `crates/digitalterrakey-ingestors/Cargo.toml`**

Modify `Cargo.toml` `members`:
```toml
members = [
    "crates/digitalterrakey-domain",
    "crates/digitalterrakey-crypto",
    "crates/digitalterrakey-wave",
    "crates/digitalterrakey-ingestors",
]
```

Create `crates/digitalterrakey-ingestors/Cargo.toml`:
```toml
[package]
name = "digitalterrakey-ingestors"
version.workspace = true
edition.workspace = true

[dependencies]
digitalterrakey-domain = { path = "../digitalterrakey-domain", default-features = false }
digitalterrakey-crypto = { path = "../digitalterrakey-crypto" }
tokio.workspace = true
reqwest.workspace = true
serde.workspace = true
serde_json.workspace = true
hmac.workspace = true
sha2.workspace = true
subtle.workspace = true
hex.workspace = true
tracing.workspace = true
thiserror.workspace = true

[dev-dependencies]
wiremock.workspace = true
```

- [ ] **Step 2: Create `crates/digitalterrakey-ingestors/src/lib.rs` with failing unit + `wiremock` tests**

Create `crates/digitalterrakey-ingestors/src/lib.rs`:
```rust
pub mod buoys;
pub mod circuit;

pub use buoys::*;
pub use circuit::*;

use digitalterrakey_domain::{
    BioPulseTickEvent, BuoyOrigin, BuoySourceKind, BuoyTelemetry, KrakenAlert,
    LighthouseDropEvent, PingCurrent, TideEvent,
};

#[derive(Debug, Clone)]
pub enum IngestMessage {
    Buoy(BuoyTelemetry),
    Tide(TideEvent),
    Bio(BioPulseTickEvent),
    Maritime(LighthouseDropEvent),
    Kraken(KrakenAlert),
    PingCurrent(PingCurrent),
}

pub fn seed_default_buoys() -> Vec<BuoyOrigin> {
    vec![
        BuoyOrigin { buoy_id: "NDBC-46026".into(), name: "San Francisco Offshore".into(), source_kind: BuoySourceKind::NoaaNdbc, lat: 37.755, lon: -122.839 },
        BuoyOrigin { buoy_id: "NDBC-42001".into(), name: "Mid Gulf of Mexico".into(), source_kind: BuoySourceKind::NoaaNdbc, lat: 25.926, lon: -89.662 },
        BuoyOrigin { buoy_id: "NDBC-41009".into(), name: "Canaveral East".into(), source_kind: BuoySourceKind::NoaaNdbc, lat: 28.508, lon: -80.185 },
        BuoyOrigin { buoy_id: "COOPS-9414290".into(), name: "Golden Gate Tide Gauge".into(), source_kind: BuoySourceKind::NoaaCoOps, lat: 37.806, lon: -122.465 },
        BuoyOrigin { buoy_id: "METEO-GDL".into(), name: "Guadalajara Terrestrial Anchor".into(), source_kind: BuoySourceKind::OpenMeteo, lat: 20.6597, lon: -103.3496 },
        BuoyOrigin { buoy_id: "METEO-TOKYO".into(), name: "Tokyo Bay Weather Anchor".into(), source_kind: BuoySourceKind::OpenMeteo, lat: 35.6762, lon: 139.6503 },
        BuoyOrigin { buoy_id: "METEO-MADRID".into(), name: "Iberia Weather Anchor".into(), source_kind: BuoySourceKind::OpenMeteo, lat: 40.4168, lon: -3.7038 },
        BuoyOrigin { buoy_id: "USGS-RING-FIRE".into(), name: "Circum-Pacific Seismic Anchor".into(), source_kind: BuoySourceKind::UsgsSeismic, lat: 19.4326, lon: -99.1332 },
    ]
}

#[cfg(test)]
mod part1_tests {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[test]
    fn circuit_breaker_opens_after_five_failures_and_recovers_after_cooldown() {
        let mut cb = CircuitBreaker::new(5, 60);
        assert!(cb.allow_request(100));
        for i in 0..5 {
            cb.record_failure(100 + i);
        }
        assert_eq!(cb.status(), ConnectorStatus::CircuitOpen);
        assert!(!cb.allow_request(120));
        assert!(cb.allow_request(165)); // cooldown elapsed -> half-open probe allowed
        cb.record_success();
        assert_eq!(cb.status(), ConnectorStatus::Healthy);
    }

    #[tokio::test]
    async fn buoy_fetchers_parse_mocked_noaa_openmeteo_and_usgs() {
        let server = MockServer::start().await;

        let ndbc_sample = "#YY  MM DD hh mm WDIR WSPD GST  WVHT   DPD   APD MWD   PRES  ATMP  WTMP\n\
                           #yr  mo dy hr mn degT m/s  m/s     m   sec   sec degT   hPa  degC  degC\n\
                           2026 12 06 12 00 280  6.2  8.1  1.80  11.0   7.2 290 1016.4  15.2  14.1\n";
        Mock::given(method("GET")).and(path("/ndbc"))
            .respond_with(ResponseTemplate::new(200).set_body_string(ndbc_sample))
            .mount(&server).await;

        Mock::given(method("GET")).and(path("/coops"))
            .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"data":[{"t":"2026-12-06 12:00","v":"1.425"}]}"#))
            .mount(&server).await;

        Mock::given(method("GET")).and(path("/meteo"))
            .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"current":{"temperature_2m":21.5,"wind_speed_10m":4.2,"surface_pressure":1014.8}}"#))
            .mount(&server).await;

        Mock::given(method("GET")).and(path("/usgs"))
            .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"features":[{"id":"us7000","properties":{"mag":4.7,"time":1796558400000}}]}"#))
            .mount(&server).await;

        let client = reqwest::Client::builder().timeout(std::time::Duration::from_secs(5)).build().unwrap();
        let ndbc = fetch_ndbc_buoy(&client, &format!("{}/ndbc", server.uri()), "NDBC-46026").await.unwrap();
        assert_eq!(ndbc.wave_height_m, Some(1.8));
        assert_eq!(ndbc.pressure_hpa, Some(1016.4));

        let coops = fetch_coops_tide(&client, &format!("{}/coops", server.uri()), "COOPS-9414290").await.unwrap();
        assert_eq!(coops.tide_level_m, Some(1.425));

        let meteo = fetch_open_meteo(&client, &format!("{}/meteo", server.uri()), "METEO-GDL").await.unwrap();
        assert_eq!(meteo.temperature_c, Some(21.5));

        let usgs = fetch_usgs_seismic(&client, &format!("{}/usgs", server.uri()), "USGS-RING-FIRE").await.unwrap();
        assert!(!usgs.raw_payload_bytes.is_empty());
    }
}
```

- [ ] **Step 3: Run tests to verify failure**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-ingestors`
Expected: FAIL with missing `circuit.rs` and `buoys.rs`.

- [ ] **Step 4: Implement `crates/digitalterrakey-ingestors/src/circuit.rs` and `crates/digitalterrakey-ingestors/src/buoys.rs`**

Create `crates/digitalterrakey-ingestors/src/circuit.rs`:
```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectorStatus {
    Healthy,
    Degraded,
    CircuitOpen,
}

#[derive(Debug, Clone)]
pub struct CircuitBreaker {
    max_failures: u32,
    cooldown_secs: u64,
    consecutive_failures: u32,
    opened_at_sec: Option<u64>,
}

impl CircuitBreaker {
    pub fn new(max_failures: u32, cooldown_secs: u64) -> Self {
        Self {
            max_failures,
            cooldown_secs,
            consecutive_failures: 0,
            opened_at_sec: None,
        }
    }

    pub fn allow_request(&self, now_sec: u64) -> bool {
        match self.opened_at_sec {
            None => true,
            Some(opened) => now_sec.saturating_sub(opened) >= self.cooldown_secs,
        }
    }

    pub fn record_success(&mut self) {
        self.consecutive_failures = 0;
        self.opened_at_sec = None;
    }

    pub fn record_failure(&mut self, now_sec: u64) {
        self.consecutive_failures = self.consecutive_failures.saturating_add(1);
        if self.consecutive_failures >= self.max_failures {
            self.opened_at_sec = Some(now_sec);
        }
    }

    pub fn status(&self) -> ConnectorStatus {
        if self.opened_at_sec.is_some() {
            ConnectorStatus::CircuitOpen
        } else if self.consecutive_failures > 0 {
            ConnectorStatus::Degraded
        } else {
            ConnectorStatus::Healthy
        }
    }

    pub fn backoff_secs(&self) -> u64 {
        let exp = 2u64.saturating_pow(self.consecutive_failures.min(5));
        exp.clamp(2, 60)
    }
}
```

Create `crates/digitalterrakey-ingestors/src/buoys.rs`:
```rust
use digitalterrakey_domain::BuoyTelemetry;
use serde_json::Value;
use std::time::{SystemTime, UNIX_EPOCH};

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn parse_opt_f64(token: Option<&&str>) -> Option<f64> {
    let s = *token?;
    if s == "MM" || s == "999" || s == "99.00" {
        None
    } else {
        s.parse::<f64>().ok()
    }
}

pub fn parse_ndbc_realtime(buoy_id: &str, body: &str, observed_at_ms: i64) -> Option<BuoyTelemetry> {
    let data_line = body
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('#'))?;
    let cols: Vec<&str> = data_line.split_whitespace().collect();
    if cols.len() < 15 {
        return None;
    }
    Some(BuoyTelemetry {
        buoy_id: buoy_id.to_string(),
        observed_at_ms,
        wind_speed_mps: parse_opt_f64(cols.get(6)),
        wave_height_m: parse_opt_f64(cols.get(8)),
        dominant_period_s: parse_opt_f64(cols.get(9)),
        tide_level_m: None,
        pressure_hpa: parse_opt_f64(cols.get(12)),
        temperature_c: parse_opt_f64(cols.get(14)),
        raw_payload_bytes: data_line.as_bytes().to_vec(),
    })
}

pub async fn fetch_ndbc_buoy(
    client: &reqwest::Client,
    url: &str,
    buoy_id: &str,
) -> Result<BuoyTelemetry, String> {
    let text = client
        .get(url)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .text()
        .await
        .map_err(|e| e.to_string())?;
    parse_ndbc_realtime(buoy_id, &text, now_ms()).ok_or_else(|| "empty NDBC telemetry".into())
}

pub async fn fetch_coops_tide(
    client: &reqwest::Client,
    url: &str,
    buoy_id: &str,
) -> Result<BuoyTelemetry, String> {
    let bytes = client
        .get(url)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;
    let json: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let tide_val = json
        .get("data")
        .and_then(|d| d.as_array())
        .and_then(|arr| arr.last())
        .and_then(|item| item.get("v"))
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse::<f64>().ok());
    Ok(BuoyTelemetry {
        buoy_id: buoy_id.to_string(),
        observed_at_ms: now_ms(),
        wave_height_m: None,
        dominant_period_s: None,
        tide_level_m: tide_val,
        pressure_hpa: None,
        wind_speed_mps: None,
        temperature_c: None,
        raw_payload_bytes: bytes.to_vec(),
    })
}

pub async fn fetch_open_meteo(
    client: &reqwest::Client,
    url: &str,
    buoy_id: &str,
) -> Result<BuoyTelemetry, String> {
    let bytes = client
        .get(url)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;
    let json: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let cur = json.get("current");
    Ok(BuoyTelemetry {
        buoy_id: buoy_id.to_string(),
        observed_at_ms: now_ms(),
        wave_height_m: None,
        dominant_period_s: None,
        tide_level_m: None,
        pressure_hpa: cur.and_then(|c| c.get("surface_pressure")).and_then(|v| v.as_f64()),
        wind_speed_mps: cur.and_then(|c| c.get("wind_speed_10m")).and_then(|v| v.as_f64()),
        temperature_c: cur.and_then(|c| c.get("temperature_2m")).and_then(|v| v.as_f64()),
        raw_payload_bytes: bytes.to_vec(),
    })
}

pub async fn fetch_usgs_seismic(
    client: &reqwest::Client,
    url: &str,
    buoy_id: &str,
) -> Result<BuoyTelemetry, String> {
    let bytes = client
        .get(url)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;
    let _json: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    Ok(BuoyTelemetry {
        buoy_id: buoy_id.to_string(),
        observed_at_ms: now_ms(),
        wave_height_m: None,
        dominant_period_s: None,
        tide_level_m: None,
        pressure_hpa: None,
        wind_speed_mps: None,
        temperature_c: None,
        raw_payload_bytes: bytes.to_vec(),
    })
}
```

- [ ] **Step 5: Run tests**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-ingestors`
Expected: Both tests PASS without internet access.

- [ ] **Step 6: Commit Task 5**

```bash
git add -- Cargo.toml crates/digitalterrakey-ingestors/Cargo.toml crates/digitalterrakey-ingestors/src/lib.rs crates/digitalterrakey-ingestors/src/circuit.rs crates/digitalterrakey-ingestors/src/buoys.rs
git commit -m "feat(ingestors): add circuit breaker and physical buoy connectors with mocked tests"
```

---

### Task 6: `digitalterrakey-ingestors` Part 2 — Digital Tide Connectors (GDELT, Wikimedia SSE, RSS/Atom), Maritime AIS Lighthouses & FaceCheck HMAC-SHA256 Anti-Replay Privacy Verifier

**Files:**
- Modify: `crates/digitalterrakey-ingestors/src/lib.rs` (export `tide`, `maritime`, `facecheck`, and `spawn_live_ingestors`)
- Create: `crates/digitalterrakey-ingestors/src/tide.rs`
- Create: `crates/digitalterrakey-ingestors/src/maritime.rs`
- Create: `crates/digitalterrakey-ingestors/src/facecheck.rs`

**Interfaces:**
- Consumes: `digitalterrakey_domain::{BioPulseTickEvent, FaceCheckPulse, IdentityTier, Lighthouse, LighthouseDropEvent, MaritimeDropKind, TideEvent, TideSourceKind, TwoCharFragment}`, `digitalterrakey_crypto::{compute_bio_heartbeat_fragment, compute_maritime_drop_fragment, compute_tide_event_fragment}`, `digitalterrakey_ingestors::{CircuitBreaker, IngestMessage}`
- Produces:
  - `digitalterrakey_ingestors::fetch_gdelt_tide(client: &reqwest::Client, url: &str) -> Result<Vec<TideEvent>, String>`
  - `digitalterrakey_ingestors::parse_wikimedia_sse_chunk(chunk: &str) -> Vec<TideEvent>`
  - `digitalterrakey_ingestors::parse_rss_items(source_id: &str, xml: &str) -> Vec<TideEvent>`
  - `digitalterrakey_ingestors::seed_default_lighthouses() -> Vec<Lighthouse>`
  - `digitalterrakey_ingestors::fetch_digitraffic_ais(client: &reqwest::Client, url: &str, lighthouses: &[Lighthouse]) -> Result<Vec<LighthouseDropEvent>, String>`
  - `digitalterrakey_ingestors::FaceCheckRejectReason` (`InvalidSignature`, `ReplayDetected`, `PrivacyViolation`)
  - `digitalterrakey_ingestors::FaceCheckVerifier::new(secrets: std::collections::HashMap<String, String>) -> Self` with `.verify_and_extract(&mut self, key_id: &str, timestamp_sec: i64, signature_hex: &str, raw_body: &[u8], now_sec: i64) -> Result<BioPulseTickEvent, FaceCheckRejectReason>`
  - `digitalterrakey_ingestors::spawn_live_ingestors(tx: tokio::sync::mpsc::Sender<IngestMessage>) -> Vec<tokio::task::JoinHandle<()>>`

- [ ] **Step 1: Add `pub mod tide; pub mod maritime; pub mod facecheck;` and failing tests to `crates/digitalterrakey-ingestors/src/lib.rs`**

Update `crates/digitalterrakey-ingestors/src/lib.rs` to export `tide`, `maritime` & `facecheck` and add tests:
```rust
pub mod buoys;
pub mod circuit;
pub mod facecheck;
pub mod maritime;
pub mod tide;

pub use buoys::*;
pub use circuit::*;
pub use facecheck::*;
pub use maritime::*;
pub use tide::*;
```
Append test module to `crates/digitalterrakey-ingestors/src/lib.rs`:
```rust
#[cfg(test)]
mod part2_tests {
    use super::*;
    use hmac::{Hmac, Mac};
    use sha2::Sha256;
    use std::collections::HashMap;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn sign_fc(secret: &str, ts: i64, body: &[u8]) -> String {
        let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(ts.to_string().as_bytes());
        mac.update(b".");
        mac.update(body);
        hex::encode(mac.finalize().into_bytes())
    }

    #[test]
    fn facecheck_verifier_accepts_valid_and_rejects_bad_hmac_replay_and_pii() {
        let mut secrets = HashMap::new();
        secrets.insert("fc-prod-1".to_string(), "super-secret-hmac-key".to_string());
        let mut verifier = FaceCheckVerifier::new(secrets);

        let body = br#"{"fish_id":"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef","event_kind":"heartbeat","identity_tier":"kyc_id_verified","event_hash":"evt-hash-999","coarse_region":{"lat":20.66,"lon":-103.35,"precision_km":25.0},"occurred_at_ms":1700000000000}"#;
        let now = 1_700_000_010_i64;
        let sig = sign_fc("super-secret-hmac-key", now, body);

        let bio = verifier.verify_and_extract("fc-prod-1", now, &sig, body, now).unwrap();
        assert_eq!(bio.fragment.as_str().len(), 2);
        assert_eq!(bio.identity_tier, digitalterrakey_domain::IdentityTier::KycIdVerified);

        // Replay same event_hash -> ReplayDetected
        assert_eq!(
            verifier.verify_and_extract("fc-prod-1", now, &sig, body, now).unwrap_err(),
            FaceCheckRejectReason::ReplayDetected
        );

        // Expired timestamp (>60s) -> ReplayDetected
        let old_ts = now - 120;
        let old_sig = sign_fc("super-secret-hmac-key", old_ts, body);
        assert_eq!(
            verifier.verify_and_extract("fc-prod-1", old_ts, &old_sig, body, now).unwrap_err(),
            FaceCheckRejectReason::ReplayDetected
        );

        // Invalid signature -> InvalidSignature
        assert_eq!(
            verifier.verify_and_extract("fc-prod-1", now, &"00".repeat(32), body, now).unwrap_err(),
            FaceCheckRejectReason::InvalidSignature
        );

        // PII extra field -> PrivacyViolation
        let pii_body = br#"{"fish_id":"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef","event_kind":"birth","event_hash":"evt-pii","occurred_at_ms":1700000000000,"full_name":"Alice"}"#;
        let pii_sig = sign_fc("super-secret-hmac-key", now, pii_body);
        assert_eq!(
            verifier.verify_and_extract("fc-prod-1", now, &pii_sig, pii_body, now).unwrap_err(),
            FaceCheckRejectReason::PrivacyViolation
        );
    }

    #[tokio::test]
    async fn tide_parsers_extract_two_char_fragments_from_gdelt_wikimedia_and_rss() {
        let server = MockServer::start().await;
        Mock::given(method("GET")).and(path("/gdelt"))
            .respond_with(ResponseTemplate::new(200).set_body_string(
                r#"{"articles":[{"url":"https://example.org/a","title":"Ocean currents shift"},{"url":"https://example.org/b","title":"Solar flare detected"}]}"#
            ))
            .mount(&server).await;

        let client = reqwest::Client::new();
        let gdelt = fetch_gdelt_tide(&client, &format!("{}/gdelt", server.uri())).await.unwrap();
        assert_eq!(gdelt.len(), 2);

        let sse = "event: message\ndata: {\"id\":1,\"title\":\"Main_Page\"}\n\ndata: {\"id\":2,\"title\":\"Ocean\"}\n\n";
        let wiki = parse_wikimedia_sse_chunk(sse);
        assert_eq!(wiki.len(), 2);

        let rss = "<rss><channel><item><title>Storm alert</title><link>https://news.test/1</link></item></channel></rss>";
        let rss_events = parse_rss_items("rss-global", rss);
        assert_eq!(rss_events.len(), 1);

        Mock::given(method("GET")).and(path("/ais"))
            .respond_with(ResponseTemplate::new(200).set_body_string(
                r#"{"features":[{"mmsi":230123456,"geometry":{"coordinates":[24.94,60.16]},"properties":{"sog":12.4,"cog":180.0,"timestampExternal":1700000000000}}]}"#
            ))
            .mount(&server).await;
        let lhs = seed_default_lighthouses();
        let drops = fetch_digitraffic_ais(&client, &format!("{}/ais", server.uri()), &lhs).await.unwrap();
        assert_eq!(drops.len(), 1);
        assert_eq!(drops[0].port_unlocode, "FIHEL");
    }
}
```

- [ ] **Step 2: Run test to verify failure**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-ingestors`
Expected: FAIL with missing `facecheck.rs` and `tide.rs`.

- [ ] **Step 3: Implement `crates/digitalterrakey-ingestors/src/facecheck.rs`, `crates/digitalterrakey-ingestors/src/tide.rs`, and `spawn_live_ingestors`**

Create `crates/digitalterrakey-ingestors/src/facecheck.rs`:
```rust
use digitalterrakey_crypto::compute_bio_heartbeat_fragment;
use digitalterrakey_domain::{BioPulseTickEvent, FaceCheckPulse};
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::collections::{HashMap, VecDeque};
use subtle::ConstantTimeEq;

type HmacSha256 = Hmac<Sha256>;
const REPLAY_WINDOW_SECS: i64 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaceCheckRejectReason {
    InvalidSignature,
    ReplayDetected,
    PrivacyViolation,
}

pub struct FaceCheckVerifier {
    secrets: HashMap<String, String>,
    seen_hashes: HashMap<String, i64>,
    seen_order: VecDeque<(String, i64)>,
}

impl FaceCheckVerifier {
    pub fn new(secrets: HashMap<String, String>) -> Self {
        Self {
            secrets,
            seen_hashes: HashMap::new(),
            seen_order: VecDeque::new(),
        }
    }

    pub fn verify_and_extract(
        &mut self,
        key_id: &str,
        timestamp_sec: i64,
        signature_hex: &str,
        raw_body: &[u8],
        now_sec: i64,
    ) -> Result<BioPulseTickEvent, FaceCheckRejectReason> {
        let secret = self
            .secrets
            .get(key_id)
            .ok_or(FaceCheckRejectReason::InvalidSignature)?;

        let provided_sig =
            hex::decode(signature_hex).map_err(|_| FaceCheckRejectReason::InvalidSignature)?;
        let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
            .map_err(|_| FaceCheckRejectReason::InvalidSignature)?;
        mac.update(timestamp_sec.to_string().as_bytes());
        mac.update(b".");
        mac.update(raw_body);
        let expected_sig = mac.finalize().into_bytes();

        if provided_sig.len() != expected_sig.len()
            || !bool::from(provided_sig.ct_eq(expected_sig.as_slice()))
        {
            return Err(FaceCheckRejectReason::InvalidSignature);
        }

        if (now_sec - timestamp_sec).abs() > REPLAY_WINDOW_SECS {
            return Err(FaceCheckRejectReason::ReplayDetected);
        }

        let pulse: FaceCheckPulse =
            serde_json::from_slice(raw_body).map_err(|_| FaceCheckRejectReason::PrivacyViolation)?;
        pulse
            .validate_privacy()
            .map_err(|_| FaceCheckRejectReason::PrivacyViolation)?;

        // Purge expired anti-replay entries
        while let Some((old_hash, ts)) = self.seen_order.front() {
            if now_sec - *ts > REPLAY_WINDOW_SECS * 2 {
                let h = old_hash.clone();
                self.seen_order.pop_front();
                self.seen_hashes.remove(&h);
            } else {
                break;
            }
        }
        if self.seen_hashes.contains_key(&pulse.event_hash) {
            return Err(FaceCheckRejectReason::ReplayDetected);
        }
        self.seen_hashes.insert(pulse.event_hash.clone(), now_sec);
        self.seen_order.push_back((pulse.event_hash.clone(), now_sec));

        let fragment = compute_bio_heartbeat_fragment(
            &pulse.fish_id,
            pulse.event_kind,
            pulse.identity_tier,
            &pulse.event_hash,
            pulse.occurred_at_ms,
        );

        Ok(BioPulseTickEvent {
            fish_id: pulse.fish_id,
            event_kind: pulse.event_kind,
            identity_tier: pulse.identity_tier,
            is_master: pulse.is_master,
            consumed_fish_id: pulse.consumed_fish_id,
            peer_is_master: pulse.peer_is_master,
            peer_born_at_ms: pulse.peer_born_at_ms,
            fragment,
            coarse_region: pulse.coarse_region,
            occurred_at_ms: pulse.occurred_at_ms,
        })
    }
}
```

Create `crates/digitalterrakey-ingestors/src/maritime.rs`:
```rust
use digitalterrakey_crypto::compute_maritime_drop_fragment;
use digitalterrakey_domain::{Lighthouse, LighthouseDropEvent, MaritimeDropKind, PingCurrent, TwoCharFragment};
use serde_json::Value;
use sha2::{Digest, Sha256};

pub fn seed_default_lighthouses() -> Vec<Lighthouse> {
    let f0 = TwoCharFragment::new('0', 'a').expect("valid init fragment");
    vec![
        Lighthouse { lighthouse_id: "LH-MXZLO".into(), name: "Faro Puerto de Manzanillo".into(), port_unlocode: "MXZLO".into(), country_code: "MX".into(), customs_authority: "ANAM/VUCEM".into(), lat: 19.0544, lon: -104.3188, range_km: 120.0, last_fragment: f0.clone(), updated_at_ms: 0 },
        Lighthouse { lighthouse_id: "LH-MXVER".into(), name: "Faro Puerto de Veracruz".into(), port_unlocode: "MXVER".into(), country_code: "MX".into(), customs_authority: "ANAM/VUCEM".into(), lat: 19.2006, lon: -96.1342, range_km: 120.0, last_fragment: f0.clone(), updated_at_ms: 0 },
        Lighthouse { lighthouse_id: "LH-USLAX".into(), name: "Port of Los Angeles Lighthouse".into(), port_unlocode: "USLAX".into(), country_code: "US".into(), customs_authority: "US-CBP".into(), lat: 33.7405, lon: -118.2720, range_km: 150.0, last_fragment: f0.clone(), updated_at_ms: 0 },
        Lighthouse { lighthouse_id: "LH-NLRTM".into(), name: "Europort Rotterdam Lighthouse".into(), port_unlocode: "NLRTM".into(), country_code: "NL".into(), customs_authority: "EU-Customs".into(), lat: 51.9489, lon: 4.1398, range_km: 150.0, last_fragment: f0.clone(), updated_at_ms: 0 },
        Lighthouse { lighthouse_id: "LH-SGSIN".into(), name: "Raffles Strait Singapore Lighthouse".into(), port_unlocode: "SGSIN".into(), country_code: "SG".into(), customs_authority: "Singapore-Customs".into(), lat: 1.1604, lon: 103.7406, range_km: 150.0, last_fragment: f0.clone(), updated_at_ms: 0 },
        Lighthouse { lighthouse_id: "LH-FIHEL".into(), name: "Harmaja Helsinki Lighthouse".into(), port_unlocode: "FIHEL".into(), country_code: "FI".into(), customs_authority: "Finland-Tulli".into(), lat: 60.1050, lon: 24.9748, range_km: 150.0, last_fragment: f0, updated_at_ms: 0 },
    ]
}

fn nearest_lighthouse<'a>(lat: f64, lon: f64, lighthouses: &'a [Lighthouse]) -> Option<&'a Lighthouse> {
    lighthouses.iter().min_by(|a, b| {
        let da = (a.lat - lat).powi(2) + (a.lon - lon).powi(2);
        let db = (b.lat - lat).powi(2) + (b.lon - lon).powi(2);
        da.total_cmp(&db)
    })
}

pub fn seed_default_ping_targets() -> Vec<(&'static str, &'static str, &'static str, f64, f64)> {
    vec![
        ("PING-MICROSOFT", "Microsoft", "https://www.microsoft.com", 47.6423, -122.1391),
        ("PING-DISNEY", "Disney", "https://www.disney.com", 34.1561, -118.3250),
        ("PING-CLOUDFLARE", "Cloudflare", "https://1.1.1.1", 37.7801, -122.3905),
        ("PING-WIKIMEDIA", "Wikimedia", "https://www.wikimedia.org", 37.7897, -122.4000),
    ]
}

pub async fn probe_http_ping_current(
    client: &reqwest::Client,
    target_id: &str,
    org_group: &str,
    url: &str,
    lat: f64,
    lon: f64,
) -> PingCurrent {
    let start = std::time::Instant::now();
    let is_up = client
        .head(url)
        .send()
        .await
        .map(|r| r.status().is_success() || r.status().is_redirection())
        .unwrap_or(false);
    let rtt_ms = start.elapsed().as_secs_f64() * 1000.0;
    let tide_height_index = (rtt_ms / 100.0).clamp(0.1, 10.0);
    let current_knots = (rtt_ms / 25.0).clamp(0.5, 40.0);
    let probed_at_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let fragment = digitalterrakey_crypto::compute_ping_current_fragment(
        target_id,
        org_group,
        rtt_ms,
        is_up,
        probed_at_ms,
    );
    PingCurrent {
        target_id: target_id.to_string(),
        org_group: org_group.to_string(),
        url: url.to_string(),
        lat,
        lon,
        is_up,
        rtt_ms,
        tide_height_index,
        current_knots,
        fragment,
        probed_at_ms,
    }
}

pub async fn fetch_digitraffic_ais(
    client: &reqwest::Client,
    url: &str,
    lighthouses: &[Lighthouse],
) -> Result<Vec<LighthouseDropEvent>, String> {
    let bytes = client
        .get(url)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;
    let json: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    if let Some(features) = json.get("features").and_then(|f| f.as_array()) {
        for feat in features.iter().take(25) {
            let coords = feat.get("geometry").and_then(|g| g.get("coordinates")).and_then(|c| c.as_array());
            let (lon, lat) = match coords {
                Some(c) if c.len() >= 2 => (c[0].as_f64().unwrap_or(24.97), c[1].as_f64().unwrap_or(60.10)),
                _ => (24.97, 60.10),
            };
            let Some(lh) = nearest_lighthouse(lat, lon, lighthouses) else { continue };
            let mmsi = feat.get("mmsi").and_then(|v| v.as_u64()).unwrap_or(0);
            let ts = feat
                .get("properties")
                .and_then(|p| p.get("timestampExternal"))
                .and_then(|t| t.as_i64())
                .unwrap_or(0);
            let raw = feat.to_string();
            let digest_hex = hex::encode(Sha256::digest(raw.as_bytes()));
            let vessel_ref = format!("MMSI-{mmsi}");
            let frag = compute_maritime_drop_fragment(
                &lh.lighthouse_id,
                &lh.port_unlocode,
                MaritimeDropKind::AisPosition,
                &vessel_ref,
                &digest_hex,
                ts,
            );
            out.push(LighthouseDropEvent {
                arrival_id: format!("ais-{mmsi}-{ts}"),
                lighthouse_id: lh.lighthouse_id.clone(),
                port_unlocode: lh.port_unlocode.clone(),
                lat: lh.lat,
                lon: lh.lon,
                vessel_ref,
                drop_kind: MaritimeDropKind::AisPosition,
                customs_ref_hash: None,
                payload_digest_hex: digest_hex,
                fragment: frag,
                docked_at_ms: ts,
            });
        }
    }
    Ok(out)
}
```

Create `crates/digitalterrakey-ingestors/src/tide.rs`:
```rust
use crate::{fetch_coops_tide, fetch_ndbc_buoy, fetch_open_meteo, fetch_usgs_seismic, CircuitBreaker, IngestMessage};
use digitalterrakey_crypto::compute_tide_event_fragment;
use digitalterrakey_domain::{TideEvent, TideSourceKind};
use serde_json::Value;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::mpsc::Sender;
use tokio::task::JoinHandle;

fn now_ns() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0)
}

fn now_sec() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub async fn fetch_gdelt_tide(client: &reqwest::Client, url: &str) -> Result<Vec<TideEvent>, String> {
    let bytes = client
        .get(url)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;
    let json: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let ts = now_ns();
    let mut out = Vec::new();
    if let Some(articles) = json.get("articles").and_then(|a| a.as_array()) {
        for (i, art) in articles.iter().enumerate() {
            let raw = art.to_string();
            let frag = compute_tide_event_fragment("gdelt", raw.as_bytes(), ts + i as u64);
            out.push(TideEvent {
                source_kind: TideSourceKind::Gdelt,
                source_id: "gdelt".into(),
                lat: None,
                lon: None,
                fetched_at_ns: ts + i as u64,
                fragment: frag,
            });
        }
    }
    Ok(out)
}

pub fn parse_wikimedia_sse_chunk(chunk: &str) -> Vec<TideEvent> {
    let ts = now_ns();
    chunk
        .lines()
        .enumerate()
        .filter_map(|(i, line)| line.strip_prefix("data:").map(|d| (i, d.trim())))
        .filter(|(_, d)| !d.is_empty())
        .map(|(i, data)| TideEvent {
            source_kind: TideSourceKind::WikimediaSse,
            source_id: "wikimedia-sse".into(),
            lat: None,
            lon: None,
            fetched_at_ns: ts + i as u64,
            fragment: compute_tide_event_fragment("wikimedia-sse", data.as_bytes(), ts + i as u64),
        })
        .collect()
}

pub fn parse_rss_items(source_id: &str, xml: &str) -> Vec<TideEvent> {
    let ts = now_ns();
    let mut out = Vec::new();
    for (i, segment) in xml.split("<item>").skip(1).enumerate() {
        let item_body = segment.split("</item>").next().unwrap_or(segment);
        let frag = compute_tide_event_fragment(source_id, item_body.as_bytes(), ts + i as u64);
        out.push(TideEvent {
            source_kind: TideSourceKind::RssAtom,
            source_id: source_id.to_string(),
            lat: None,
            lon: None,
            fetched_at_ns: ts + i as u64,
            fragment: frag,
        });
    }
    out
}

pub fn spawn_live_ingestors(tx: Sender<IngestMessage>) -> Vec<JoinHandle<()>> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .user_agent("DigitalTerraKey-Core/1.0.0")
        .build()
        .expect("http client");

    let mut handles = Vec::new();

    // Physical buoys poller (every 120s)
    let c1 = client.clone();
    let tx1 = tx.clone();
    handles.push(tokio::spawn(async move {
        let mut cb = CircuitBreaker::new(5, 60);
        loop {
            if cb.allow_request(now_sec()) {
                let mut ok_any = false;
                for (id, url) in [
                    ("NDBC-46026", "https://www.ndbc.noaa.gov/data/realtime2/46026.txt"),
                    ("NDBC-42001", "https://www.ndbc.noaa.gov/data/realtime2/42001.txt"),
                    ("NDBC-41009", "https://www.ndbc.noaa.gov/data/realtime2/41009.txt"),
                ] {
                    if let Ok(tel) = fetch_ndbc_buoy(&c1, url, id).await {
                        let _ = tx1.try_send(IngestMessage::Buoy(tel));
                        ok_any = true;
                    }
                }
                if let Ok(tel) = fetch_coops_tide(
                    &c1,
                    "https://api.tidesandcurrents.noaa.gov/api/prod/datagetter?date=latest&station=9414290&product=water_level&datum=MLLW&units=metric&time_zone=gmt&format=json",
                    "COOPS-9414290",
                ).await {
                    let _ = tx1.try_send(IngestMessage::Buoy(tel));
                    ok_any = true;
                }
                for (id, lat, lon) in [
                    ("METEO-GDL", 20.6597, -103.3496),
                    ("METEO-TOKYO", 35.6762, 139.6503),
                    ("METEO-MADRID", 40.4168, -3.7038),
                ] {
                    let url = format!("https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}&current=temperature_2m,wind_speed_10m,surface_pressure");
                    if let Ok(tel) = fetch_open_meteo(&c1, &url, id).await {
                        let _ = tx1.try_send(IngestMessage::Buoy(tel));
                        ok_any = true;
                    }
                }
                if let Ok(tel) = fetch_usgs_seismic(
                    &c1,
                    "https://earthquake.usgs.gov/earthquakes/feed/v1.0/summary/all_hour.geojson",
                    "USGS-RING-FIRE",
                ).await {
                    let _ = tx1.try_send(IngestMessage::Buoy(tel));
                    ok_any = true;
                }
                if ok_any { cb.record_success(); } else { cb.record_failure(now_sec()); }
            }
            tokio::time::sleep(Duration::from_secs(120)).await;
        }
    }));

    // Digital tide poller (GDELT every 10s)
    let c2 = client.clone();
    let tx2 = tx.clone();
    handles.push(tokio::spawn(async move {
        let mut cb = CircuitBreaker::new(5, 60);
        let url = "https://api.gdeltproject.org/api/v2/doc/doc?query=sourcelang:eng%20OR%20sourcelang:spa&mode=artlist&maxrecords=30&format=json";
        loop {
            if cb.allow_request(now_sec()) {
                match fetch_gdelt_tide(&c2, url).await {
                    Ok(events) if !events.is_empty() => {
                        cb.record_success();
                        for ev in events {
                            let _ = tx2.try_send(IngestMessage::Tide(ev));
                        }
                    }
                    _ => cb.record_failure(now_sec()),
                }
            }
            tokio::time::sleep(Duration::from_secs(cb.backoff_secs().max(10))).await;
        }
    }));

    // Maritime AIS poller (Digitraffic Marine AIS every 60s)
    let c3 = client.clone();
    let tx3 = tx.clone();
    handles.push(tokio::spawn(async move {
        let mut cb = CircuitBreaker::new(5, 60);
        let lhs = crate::seed_default_lighthouses();
        let url = "https://meri.digitraffic.fi/api/ais/v1/locations";
        loop {
            if cb.allow_request(now_sec()) {
                match crate::fetch_digitraffic_ais(&c3, url, &lhs).await {
                    Ok(drops) if !drops.is_empty() => {
                        cb.record_success();
                        for d in drops {
                            let _ = tx3.try_send(IngestMessage::Maritime(d));
                        }
                    }
                    _ => cb.record_failure(now_sec()),
                }
            }
            tokio::time::sleep(Duration::from_secs(cb.backoff_secs().max(60))).await;
        }
    }));

    // Polite HTTP ping/current monitor for major internet ecosystems (every 45s)
    let c4 = client;
    let tx4 = tx;
    handles.push(tokio::spawn(async move {
        loop {
            for (id, org, url, lat, lon) in crate::seed_default_ping_targets() {
                let pc = crate::probe_http_ping_current(&c4, id, org, url, lat, lon).await;
                let _ = tx4.try_send(IngestMessage::PingCurrent(pc));
            }
            tokio::time::sleep(Duration::from_secs(45)).await;
        }
    }));

    handles
}
```

- [ ] **Step 4: Run tests**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-ingestors`
Expected: All unit + mocked HTTP + FaceCheck security tests PASS.

- [ ] **Step 5: Commit Task 6**

```bash
git add -- crates/digitalterrakey-ingestors/src/lib.rs crates/digitalterrakey-ingestors/src/tide.rs crates/digitalterrakey-ingestors/src/maritime.rs crates/digitalterrakey-ingestors/src/facecheck.rs
git commit -m "feat(ingestors): add digital tide, maritime AIS lighthouses, and FaceCheck verifier"
```

---

### Task 7: `digitalterrakey-server` Part 1 — SQLite WAL Storage (14 Public Tables), `AppState`, Ephemeral Forge Store & `1 Hz` Tick Orchestrator

**Files:**
- Modify: `Cargo.toml` (add `"crates/digitalterrakey-server"` to `workspace.members`)
- Create: `crates/digitalterrakey-server/Cargo.toml`
- Create: `crates/digitalterrakey-server/src/storage.rs`
- Create: `crates/digitalterrakey-server/src/state.rs`
- Create: `crates/digitalterrakey-server/src/ticker.rs`
- Create: `crates/digitalterrakey-server/src/lib.rs` (minimal export shell for Task 7 tests; extended in Task 8)

**Interfaces:**
- Consumes: `digitalterrakey_domain::*`, `digitalterrakey_crypto::*`, `digitalterrakey_wave::*`, `digitalterrakey_ingestors::*`
- Produces:
  - `digitalterrakey_server::storage::PublicStore::open(path: &str) -> Result<Self, rusqlite::Error>` with:
    - `.upsert_architect_version(&self, m: &ArchitectVersionManifest) -> rusqlite::Result<()>`
    - `.list_architect_versions(&self) -> rusqlite::Result<Vec<ArchitectVersionManifest>>`
    - `.upsert_buoy(&self, b: &BuoyTickState) -> rusqlite::Result<()>`
    - `.insert_public_pulse(&self, p: &PublicPulse, buoy_states: &[BuoyTickState]) -> rusqlite::Result<()>`
    - `.get_latest_pulse(&self) -> rusqlite::Result<Option<PublicPulse>>`
    - `.get_pulse_and_leaves(&self, tick: i64) -> rusqlite::Result<Option<(PublicPulse, Vec<BuoyTickState>)>>`
    - `.upsert_geographic_account(&self, id: &str, name: &str, lat: f64, lon: f64, api_key_sha256: &str) -> rusqlite::Result<()>`
    - `.find_geographic_account_by_key_hash(&self, api_key_sha256: &str) -> rusqlite::Result<Option<(String, f64, f64)>>`
    - `.list_reefs(&self, water: Option<WaterType>, kind: Option<EcosystemKind>, presence: Option<PresenceState>) -> rusqlite::Result<Vec<ReefEcosystem>>`
    - `.upsert_lighthouse(&self, lh: &Lighthouse) -> rusqlite::Result<()>`
    - `.list_lighthouses(&self) -> rusqlite::Result<Vec<Lighthouse>>`
    - `.get_lighthouse(&self, lighthouse_id: &str) -> rusqlite::Result<Option<Lighthouse>>`
    - `.record_vessel_arrival(&self, ev: &LighthouseDropEvent) -> rusqlite::Result<()>`
    - `.list_lighthouse_arrivals(&self, lighthouse_id: &str, limit: usize) -> rusqlite::Result<Vec<LighthouseDropEvent>>`
    - `.record_bio_snapshot_receipt(&self, r: &BioSnapshotReceipt) -> rusqlite::Result<()>`
    - `.list_fish_snapshots(&self, fish_id: &str, from_ms: Option<i64>, to_ms: Option<i64>, identity_tier: Option<IdentityTier>) -> rusqlite::Result<Vec<BioSnapshotReceipt>>`
    - `.upsert_fish_birth_or_heartbeat(&self, bio: &BioPulseTickEvent) -> rusqlite::Result<()>`
    - `.apply_fish_consumption(&self, bio: &BioPulseTickEvent, tick_unix_sec: i64, pulse_hash: &str) -> rusqlite::Result<Option<ConsumedFishRecord>>`
    - `.get_fish_profile(&self, fish_id: &str, window: FishDietWindow, now_ms: i64, from_ms: Option<i64>, to_ms: Option<i64>) -> rusqlite::Result<Option<FishProfile>>`
  - `digitalterrakey_server::state::{AppConfig, AppState, ForgeSession, ForgePick}`
  - `digitalterrakey_server::ticker::{run_single_tick, spawn_tick_loop}`

- [ ] **Step 1: Add `crates/digitalterrakey-server` to root `Cargo.toml` and create `crates/digitalterrakey-server/Cargo.toml`**

Modify `Cargo.toml` `members`:
```toml
members = [
    "crates/digitalterrakey-domain",
    "crates/digitalterrakey-crypto",
    "crates/digitalterrakey-wave",
    "crates/digitalterrakey-ingestors",
    "crates/digitalterrakey-server",
]
```

Create `crates/digitalterrakey-server/Cargo.toml`:
```toml
[package]
name = "digitalterrakey-server"
version.workspace = true
edition.workspace = true

[dependencies]
digitalterrakey-domain = { path = "../digitalterrakey-domain" }
digitalterrakey-crypto = { path = "../digitalterrakey-crypto" }
digitalterrakey-wave = { path = "../digitalterrakey-wave" }
digitalterrakey-ingestors = { path = "../digitalterrakey-ingestors" }
tokio.workspace = true
axum.workspace = true
tower-http.workspace = true
rusqlite.workspace = true
utoipa.workspace = true
serde.workspace = true
serde_json.workspace = true
sha2.workspace = true
subtle.workspace = true
hex.workspace = true
zeroize.workspace = true
rand_core.workspace = true
tracing.workspace = true
tracing-subscriber.workspace = true
uuid.workspace = true
```

- [ ] **Step 2: Create `crates/digitalterrakey-server/src/lib.rs` with failing storage + tick orchestrator tests**

Create `crates/digitalterrakey-server/src/lib.rs`:
```rust
pub mod state;
pub mod storage;
pub mod ticker;

#[cfg(test)]
mod part1_tests {
    use crate::state::{AppConfig, AppState};
    use crate::ticker::run_single_tick;
    use digitalterrakey_crypto::verify_public_pulse;
    use digitalterrakey_domain::*;

    #[tokio::test]
    async fn public_store_initializes_six_tables_and_tick_persists_signed_pulse() {
        let cfg = AppConfig::in_memory_for_test();
        let state = AppState::new(cfg).unwrap();

        let versions = state.store.lock().await.list_architect_versions().unwrap();
        assert_eq!(versions.len(), 1);
        assert_eq!(versions[0].version, ARCHITECT_VERSION);

        let msg = run_single_tick(&state, 1_700_000_001).await;
        verify_public_pulse(&msg.pulse, &state.signer.public_key_hex()).unwrap();

        let (stored, leaves) = state
            .store
            .lock()
            .await
            .get_pulse_and_leaves(1_700_000_001)
            .unwrap()
            .expect("pulse persisted");
        assert_eq!(stored.pulse_hash, msg.pulse.pulse_hash);
        assert!(!leaves.is_empty());
    }
}
```

- [ ] **Step 3: Run test to verify failure**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-server`
Expected: FAIL with missing `storage.rs`, `state.rs`, `ticker.rs`.

- [ ] **Step 4: Implement `storage.rs`, `state.rs`, and `ticker.rs`**

Create `crates/digitalterrakey-server/src/storage.rs`:
```rust
use digitalterrakey_domain::{
    resolve_fish_winner, AlertSeverity, ArchitectVersionManifest, BioPulseTickEvent,
    BioSnapshotReceipt, BuoyTickState, ConsumedFishRecord, EcosystemKind, EntropyHealth,
    FaceCheckEventKind, FishDietSummary, FishDietWindow, FishProfile, FishWinReason, HeatmapCell,
    IdentityTier, KrakenAlert, KrakenKind, Lighthouse, LighthouseDropEvent, MaritimeDropKind,
    OpportunitySignal, PingCurrent, PresenceState, PublicPulse, ReefEcosystem, TopPlaceInsight,
    TwoCharFragment, WaterType,
};
use rusqlite::{params, Connection, OptionalExtension};

pub struct PublicStore {
    conn: Connection,
}

impl PublicStore {
    pub fn open(path: &str) -> rusqlite::Result<Self> {
        let conn = if path == ":memory:" {
            Connection::open_in_memory()?
        } else {
            Connection::open(path)?
        };
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA foreign_keys = ON;
             CREATE TABLE IF NOT EXISTS architect_versions (
                 version TEXT PRIMARY KEY,
                 spec_sha256 TEXT NOT NULL,
                 published_at_ms INTEGER NOT NULL,
                 notes TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS buoys (
                 buoy_id TEXT PRIMARY KEY,
                 name TEXT NOT NULL,
                 source_kind TEXT NOT NULL,
                 lat REAL NOT NULL,
                 lon REAL NOT NULL,
                 last_telemetry_json TEXT NOT NULL,
                 last_root_hex TEXT NOT NULL,
                 updated_at_ms INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS geographic_accounts (
                 account_id TEXT PRIMARY KEY,
                 name TEXT NOT NULL,
                 lat REAL NOT NULL,
                 lon REAL NOT NULL,
                 api_key_hash TEXT NOT NULL,
                 enabled INTEGER NOT NULL DEFAULT 1,
                 created_at_ms INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS public_pulses (
                 tick_unix_sec INTEGER PRIMARY KEY,
                 architect_version TEXT NOT NULL,
                 prev_pulse_hash TEXT NOT NULL,
                 buoys_merkle_root TEXT NOT NULL,
                 tide_batch_hash TEXT NOT NULL,
                 pulse_hash TEXT NOT NULL,
                 canonical_bytes_hex TEXT NOT NULL,
                 buoys_leaves_json TEXT NOT NULL,
                 signature_hex TEXT NOT NULL,
                 health_status TEXT NOT NULL,
                 tide_count INTEGER NOT NULL,
                 bio_count INTEGER NOT NULL,
                 maritime_count INTEGER NOT NULL DEFAULT 0,
                 created_at_ms INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS reefs (
                 reef_id TEXT PRIMARY KEY,
                 name TEXT NOT NULL,
                 lat REAL NOT NULL,
                 lon REAL NOT NULL,
                 depth_m REAL NOT NULL,
                 water_type TEXT NOT NULL,
                 ecosystem_kind TEXT NOT NULL,
                 presence_state TEXT NOT NULL,
                 metadata_json TEXT NOT NULL,
                 updated_at_ms INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS opportunity_signals (
                 signal_id TEXT PRIMARY KEY,
                 reef_id TEXT NOT NULL,
                 category TEXT NOT NULL,
                 confidence REAL NOT NULL,
                 detected_at_ms INTEGER NOT NULL,
                 FOREIGN KEY (reef_id) REFERENCES reefs(reef_id)
             );
             CREATE TABLE IF NOT EXISTS lighthouses (
                 lighthouse_id TEXT PRIMARY KEY,
                 name TEXT NOT NULL,
                 port_unlocode TEXT NOT NULL,
                 country_code TEXT NOT NULL,
                 customs_authority TEXT NOT NULL,
                 lat REAL NOT NULL,
                 lon REAL NOT NULL,
                 range_km REAL NOT NULL,
                 last_fragment TEXT NOT NULL,
                 updated_at_ms INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS vessel_arrivals (
                 arrival_id TEXT PRIMARY KEY,
                 lighthouse_id TEXT NOT NULL,
                 port_unlocode TEXT NOT NULL,
                 lat REAL NOT NULL,
                 lon REAL NOT NULL,
                 vessel_ref TEXT NOT NULL,
                 drop_kind TEXT NOT NULL,
                 customs_ref_hash TEXT,
                 payload_digest_hex TEXT NOT NULL,
                 extracted_fragment TEXT NOT NULL,
                 docked_at_ms INTEGER NOT NULL,
                 FOREIGN KEY (lighthouse_id) REFERENCES lighthouses(lighthouse_id)
             );
             CREATE TABLE IF NOT EXISTS bio_snapshot_receipts (
                 receipt_id TEXT PRIMARY KEY,
                 fish_id TEXT NOT NULL,
                 event_kind TEXT NOT NULL,
                 identity_tier TEXT NOT NULL,
                 extracted_fragment TEXT NOT NULL,
                 tick_unix_sec INTEGER NOT NULL,
                 pulse_hash TEXT NOT NULL,
                 occurred_at_ms INTEGER NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_bio_receipts_fish_time ON bio_snapshot_receipts (fish_id, occurred_at_ms DESC);
             CREATE TABLE IF NOT EXISTS fish_registry (
                 fish_id TEXT PRIMARY KEY,
                 is_master INTEGER NOT NULL DEFAULT 0,
                 identity_tier TEXT NOT NULL,
                 born_at_ms INTEGER NOT NULL,
                 merged_into_fish_id TEXT,
                 updated_at_ms INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS fish_consumptions (
                 consumption_id TEXT PRIMARY KEY,
                 winner_fish_id TEXT NOT NULL,
                 consumed_fish_id TEXT NOT NULL,
                 win_reason TEXT NOT NULL,
                 tick_unix_sec INTEGER NOT NULL,
                 pulse_hash TEXT NOT NULL,
                 consumed_at_ms INTEGER NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_fish_consumptions_winner ON fish_consumptions (winner_fish_id, consumed_at_ms DESC);
             CREATE TABLE IF NOT EXISTS kraken_alerts (
                 alert_id TEXT PRIMARY KEY,
                 kind TEXT NOT NULL,
                 severity TEXT NOT NULL,
                 is_simulation INTEGER NOT NULL DEFAULT 0,
                 region_name TEXT NOT NULL,
                 lat REAL NOT NULL,
                 lon REAL NOT NULL,
                 radius_km REAL NOT NULL,
                 summary TEXT NOT NULL,
                 extracted_fragment TEXT NOT NULL,
                 detected_at_ms INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS ping_currents (
                 target_id TEXT PRIMARY KEY,
                 org_group TEXT NOT NULL,
                 url TEXT NOT NULL,
                 lat REAL NOT NULL,
                 lon REAL NOT NULL,
                 is_up INTEGER NOT NULL,
                 rtt_ms REAL NOT NULL,
                 tide_height_index REAL NOT NULL,
                 current_knots REAL NOT NULL,
                 last_fragment TEXT NOT NULL,
                 probed_at_ms INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS api_keys (
                 key_id TEXT PRIMARY KEY,
                 client_name TEXT NOT NULL,
                 key_sha256 TEXT NOT NULL UNIQUE,
                 scopes_json TEXT NOT NULL,
                 enabled INTEGER NOT NULL DEFAULT 1,
                 created_at_ms INTEGER NOT NULL
             );",
        )?;
        Ok(Self { conn })
    }

    pub fn upsert_architect_version(&self, m: &ArchitectVersionManifest) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO architect_versions (version, spec_sha256, published_at_ms, notes)
             VALUES (?1, ?2, ?3, ?4)",
            params![m.version, m.spec_sha256, m.published_at_ms, m.notes],
        )?;
        Ok(())
    }

    pub fn list_architect_versions(&self) -> rusqlite::Result<Vec<ArchitectVersionManifest>> {
        let mut stmt = self.conn.prepare(
            "SELECT version, spec_sha256, published_at_ms, notes FROM architect_versions ORDER BY published_at_ms ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(ArchitectVersionManifest {
                version: r.get(0)?,
                spec_sha256: r.get(1)?,
                published_at_ms: r.get(2)?,
                notes: r.get(3)?,
            })
        })?;
        rows.collect()
    }

    pub fn upsert_buoy(&self, b: &BuoyTickState) -> rusqlite::Result<()> {
        let kind = serde_json::to_string(&b.source_kind).unwrap_or_default();
        let meta = serde_json::to_string(b).unwrap_or_default();
        self.conn.execute(
            "INSERT INTO buoys (buoy_id, name, source_kind, lat, lon, last_telemetry_json, last_root_hex, updated_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(buoy_id) DO UPDATE SET
               last_telemetry_json = excluded.last_telemetry_json,
               last_root_hex = excluded.last_root_hex,
               updated_at_ms = excluded.updated_at_ms",
            params![b.buoy_id, b.name, kind, b.lat, b.lon, meta, b.root_hex, b.last_observed_at_ms],
        )?;
        Ok(())
    }

    pub fn insert_public_pulse(&self, p: &PublicPulse, leaves: &[BuoyTickState]) -> rusqlite::Result<()> {
        let leaves_json = serde_json::to_string(leaves).unwrap_or_else(|_| "[]".into());
        let health = serde_json::to_string(&p.health_status).unwrap_or_else(|_| "\"degraded\"".into());
        self.conn.execute(
            "INSERT OR REPLACE INTO public_pulses (
                 tick_unix_sec, architect_version, prev_pulse_hash, buoys_merkle_root,
                 tide_batch_hash, pulse_hash, canonical_bytes_hex, buoys_leaves_json,
                 signature_hex, health_status, tide_count, bio_count, maritime_count, created_at_ms
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![
                p.tick_unix_sec,
                p.architect_version,
                p.prev_pulse_hash,
                p.buoys_merkle_root,
                p.tide_batch_hash,
                p.pulse_hash,
                p.canonical_bytes_hex,
                leaves_json,
                p.signature_hex,
                health,
                p.tide_count,
                p.bio_count,
                p.maritime_count,
                p.tick_unix_sec * 1000
            ],
        )?;
        Ok(())
    }

    pub fn get_latest_pulse(&self) -> rusqlite::Result<Option<PublicPulse>> {
        let mut stmt = self.conn.prepare(
            "SELECT tick_unix_sec, architect_version, prev_pulse_hash, buoys_merkle_root,
                    tide_batch_hash, pulse_hash, canonical_bytes_hex, signature_hex,
                    health_status, tide_count, bio_count, maritime_count
             FROM public_pulses ORDER BY tick_unix_sec DESC LIMIT 1",
        )?;
        stmt.query_row([], Self::row_to_pulse).optional()
    }

    pub fn get_pulse_and_leaves(&self, tick: i64) -> rusqlite::Result<Option<(PublicPulse, Vec<BuoyTickState>)>> {
        let mut stmt = self.conn.prepare(
            "SELECT tick_unix_sec, architect_version, prev_pulse_hash, buoys_merkle_root,
                    tide_batch_hash, pulse_hash, canonical_bytes_hex, signature_hex,
                    health_status, tide_count, bio_count, maritime_count, buoys_leaves_json
             FROM public_pulses WHERE tick_unix_sec = ?1",
        )?;
        stmt.query_row(params![tick], |r| {
            let pulse = Self::row_to_pulse(r)?;
            let leaves_json: String = r.get(12)?;
            let leaves: Vec<BuoyTickState> = serde_json::from_str(&leaves_json).unwrap_or_default();
            Ok((pulse, leaves))
        })
        .optional()
    }

    fn row_to_pulse(r: &rusqlite::Row<'_>) -> rusqlite::Result<PublicPulse> {
        let health_str: String = r.get(8)?;
        let health_status: EntropyHealth =
            serde_json::from_str(&health_str).unwrap_or(EntropyHealth::Degraded);
        Ok(PublicPulse {
            tick_unix_sec: r.get(0)?,
            architect_version: r.get(1)?,
            prev_pulse_hash: r.get(2)?,
            buoys_merkle_root: r.get(3)?,
            tide_batch_hash: r.get(4)?,
            pulse_hash: r.get(5)?,
            canonical_bytes_hex: r.get(6)?,
            signature_hex: r.get(7)?,
            health_status,
            tide_count: r.get(9)?,
            bio_count: r.get(10)?,
            maritime_count: r.get(11)?,
        })
    }

    pub fn upsert_geographic_account(
        &self,
        account_id: &str,
        name: &str,
        lat: f64,
        lon: f64,
        api_key_hash: &str,
    ) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO geographic_accounts (account_id, name, lat, lon, api_key_hash, enabled, created_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, 1, 0)",
            params![account_id, name, lat, lon, api_key_hash],
        )?;
        Ok(())
    }

    pub fn find_geographic_account_by_key_hash(
        &self,
        api_key_hash: &str,
    ) -> rusqlite::Result<Option<(String, f64, f64)>> {
        self.conn
            .query_row(
                "SELECT account_id, lat, lon FROM geographic_accounts WHERE api_key_hash = ?1 AND enabled = 1",
                params![api_key_hash],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
    }

    pub fn upsert_probed_reef(
        &self,
        place_id: &str,
        name: &str,
        lat: f64,
        lon: f64,
        has_website: bool,
        has_app: bool,
        now_ms: i64,
    ) -> rusqlite::Result<PresenceState> {
        let presence = if has_website || has_app {
            PresenceState::PhysicalAndDigital
        } else {
            PresenceState::PhysicalOnly
        };
        let presence_s = serde_json::to_string(&presence).unwrap_or_else(|_| "\"physical_only\"".into());
        self.conn.execute(
            "INSERT INTO reefs (reef_id, name, lat, lon, depth_m, water_type, ecosystem_kind, presence_state, metadata_json, updated_at_ms)
             VALUES (?1, ?2, ?3, ?4, 10.0, '\"freshwater\"', '\"coral_reef\"', ?5, '{}', ?6)
             ON CONFLICT(reef_id) DO UPDATE SET
               name = excluded.name,
               presence_state = excluded.presence_state,
               updated_at_ms = excluded.updated_at_ms",
            params![place_id, name, lat, lon, presence_s, now_ms],
        )?;
        if presence == PresenceState::PhysicalOnly {
            self.conn.execute(
                "INSERT OR IGNORE INTO opportunity_signals (signal_id, reef_id, category, confidence, detected_at_ms)
                 VALUES (?1, ?2, 'missing_website', 0.95, ?3)",
                params![format!("opp-{place_id}-web"), place_id, now_ms],
            )?;
        }
        Ok(presence)
    }

    pub fn list_reefs(
        &self,
        water: Option<WaterType>,
        kind: Option<EcosystemKind>,
        presence: Option<PresenceState>,
    ) -> rusqlite::Result<Vec<ReefEcosystem>> {
        let mut stmt = self.conn.prepare(
            "SELECT reef_id, name, lat, lon, depth_m, water_type, ecosystem_kind, presence_state, updated_at_ms
             FROM reefs ORDER BY updated_at_ms DESC",
        )?;
        let all: Vec<ReefEcosystem> = stmt
            .query_map([], |r| {
                let reef_id: String = r.get(0)?;
                let wt: WaterType = serde_json::from_str(&r.get::<_, String>(5)?).unwrap_or(WaterType::Saltwater);
                let ek: EcosystemKind = serde_json::from_str(&r.get::<_, String>(6)?).unwrap_or(EcosystemKind::CoralReef);
                let ps: PresenceState = serde_json::from_str(&r.get::<_, String>(7)?).unwrap_or(PresenceState::PhysicalAndDigital);
                Ok(ReefEcosystem {
                    reef_id,
                    name: r.get(1)?,
                    lat: r.get(2)?,
                    lon: r.get(3)?,
                    depth_m: r.get(4)?,
                    water_type: wt,
                    ecosystem_kind: ek,
                    presence_state: ps,
                    opportunity_signals: Vec::new(),
                    updated_at_ms: r.get(8)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;

        let mut filtered = Vec::new();
        for mut reef in all {
            if water.is_some_and(|w| w != reef.water_type)
                || kind.is_some_and(|k| k != reef.ecosystem_kind)
                || presence.is_some_and(|p| p != reef.presence_state)
            {
                continue;
            }
            let mut sig_stmt = self.conn.prepare(
                "SELECT signal_id, reef_id, category, confidence, detected_at_ms FROM opportunity_signals WHERE reef_id = ?1",
            )?;
            reef.opportunity_signals = sig_stmt
                .query_map(params![&reef.reef_id], |s| {
                    Ok(OpportunitySignal {
                        signal_id: s.get(0)?,
                        reef_id: s.get(1)?,
                        category: s.get(2)?,
                        confidence: s.get(3)?,
                        detected_at_ms: s.get(4)?,
                    })
                })?
                .collect::<rusqlite::Result<_>>()?;
            filtered.push(reef);
        }
        Ok(filtered)
    }

    pub fn upsert_lighthouse(&self, lh: &Lighthouse) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO lighthouses (lighthouse_id, name, port_unlocode, country_code, customs_authority, lat, lon, range_km, last_fragment, updated_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
             ON CONFLICT(lighthouse_id) DO UPDATE SET
               last_fragment = excluded.last_fragment,
               updated_at_ms = excluded.updated_at_ms",
            params![
                lh.lighthouse_id,
                lh.name,
                lh.port_unlocode,
                lh.country_code,
                lh.customs_authority,
                lh.lat,
                lh.lon,
                lh.range_km,
                lh.last_fragment.as_str(),
                lh.updated_at_ms
            ],
        )?;
        Ok(())
    }

    fn row_to_lighthouse(r: &rusqlite::Row<'_>) -> rusqlite::Result<Lighthouse> {
        let frag_s: String = r.get(8)?;
        let b = frag_s.as_bytes();
        let frag = TwoCharFragment::new(b[0] as char, b[1] as char)
            .unwrap_or_else(|_| TwoCharFragment::new('0', 'a').expect("valid"));
        Ok(Lighthouse {
            lighthouse_id: r.get(0)?,
            name: r.get(1)?,
            port_unlocode: r.get(2)?,
            country_code: r.get(3)?,
            customs_authority: r.get(4)?,
            lat: r.get(5)?,
            lon: r.get(6)?,
            range_km: r.get(7)?,
            last_fragment: frag,
            updated_at_ms: r.get(9)?,
        })
    }

    pub fn list_lighthouses(&self) -> rusqlite::Result<Vec<Lighthouse>> {
        let mut stmt = self.conn.prepare(
            "SELECT lighthouse_id, name, port_unlocode, country_code, customs_authority, lat, lon, range_km, last_fragment, updated_at_ms
             FROM lighthouses ORDER BY lighthouse_id ASC",
        )?;
        stmt.query_map([], Self::row_to_lighthouse)?.collect()
    }

    pub fn get_lighthouse(&self, lighthouse_id: &str) -> rusqlite::Result<Option<Lighthouse>> {
        let mut stmt = self.conn.prepare(
            "SELECT lighthouse_id, name, port_unlocode, country_code, customs_authority, lat, lon, range_km, last_fragment, updated_at_ms
             FROM lighthouses WHERE lighthouse_id = ?1",
        )?;
        stmt.query_row(params![lighthouse_id], Self::row_to_lighthouse).optional()
    }

    pub fn record_vessel_arrival(&self, ev: &LighthouseDropEvent) -> rusqlite::Result<()> {
        let kind_s = serde_json::to_string(&ev.drop_kind).unwrap_or_else(|_| "\"vessel_arrival\"".into());
        self.conn.execute(
            "INSERT OR REPLACE INTO vessel_arrivals (
                 arrival_id, lighthouse_id, port_unlocode, lat, lon, vessel_ref,
                 drop_kind, customs_ref_hash, payload_digest_hex, extracted_fragment, docked_at_ms
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                ev.arrival_id,
                ev.lighthouse_id,
                ev.port_unlocode,
                ev.lat,
                ev.lon,
                ev.vessel_ref,
                kind_s,
                ev.customs_ref_hash,
                ev.payload_digest_hex,
                ev.fragment.as_str(),
                ev.docked_at_ms
            ],
        )?;
        self.conn.execute(
            "UPDATE lighthouses SET last_fragment = ?1, updated_at_ms = ?2 WHERE lighthouse_id = ?3",
            params![ev.fragment.as_str(), ev.docked_at_ms, ev.lighthouse_id],
        )?;
        Ok(())
    }

    pub fn list_lighthouse_arrivals(&self, lighthouse_id: &str, limit: usize) -> rusqlite::Result<Vec<LighthouseDropEvent>> {
        let mut stmt = self.conn.prepare(
            "SELECT arrival_id, lighthouse_id, port_unlocode, lat, lon, vessel_ref,
                    drop_kind, customs_ref_hash, payload_digest_hex, extracted_fragment, docked_at_ms
             FROM vessel_arrivals WHERE lighthouse_id = ?1 ORDER BY docked_at_ms DESC LIMIT ?2",
        )?;
        stmt.query_map(params![lighthouse_id, limit as i64], |r| {
            let dk: MaritimeDropKind = serde_json::from_str(&r.get::<_, String>(6)?).unwrap_or(MaritimeDropKind::VesselArrival);
            let f_s: String = r.get(9)?;
            let b = f_s.as_bytes();
            let frag = TwoCharFragment::new(b[0] as char, b[1] as char)
                .unwrap_or_else(|_| TwoCharFragment::new('0', 'a').expect("valid"));
            Ok(LighthouseDropEvent {
                arrival_id: r.get(0)?,
                lighthouse_id: r.get(1)?,
                port_unlocode: r.get(2)?,
                lat: r.get(3)?,
                lon: r.get(4)?,
                vessel_ref: r.get(5)?,
                drop_kind: dk,
                customs_ref_hash: r.get(7)?,
                payload_digest_hex: r.get(8)?,
                fragment: frag,
                docked_at_ms: r.get(10)?,
            })
        })?
        .collect()
    }

    pub fn record_bio_snapshot_receipt(&self, r: &BioSnapshotReceipt) -> rusqlite::Result<()> {
        let kind_s = serde_json::to_string(&r.event_kind).unwrap_or_else(|_| "\"heartbeat\"".into());
        let tier_s = serde_json::to_string(&r.identity_tier).unwrap_or_else(|_| "\"unverified\"".into());
        self.conn.execute(
            "INSERT OR IGNORE INTO bio_snapshot_receipts (
                 receipt_id, fish_id, event_kind, identity_tier, extracted_fragment,
                 tick_unix_sec, pulse_hash, occurred_at_ms
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                r.receipt_id,
                r.fish_id,
                kind_s,
                tier_s,
                r.extracted_fragment.as_str(),
                r.tick_unix_sec,
                r.pulse_hash,
                r.occurred_at_ms
            ],
        )?;
        Ok(())
    }

    pub fn list_fish_snapshots(
        &self,
        fish_id: &str,
        from_ms: Option<i64>,
        to_ms: Option<i64>,
        identity_tier: Option<IdentityTier>,
    ) -> rusqlite::Result<Vec<BioSnapshotReceipt>> {
        let mut stmt = self.conn.prepare(
            "SELECT receipt_id, fish_id, event_kind, identity_tier, extracted_fragment,
                    tick_unix_sec, pulse_hash, occurred_at_ms
             FROM bio_snapshot_receipts WHERE fish_id = ?1 ORDER BY occurred_at_ms DESC LIMIT 200",
        )?;
        let rows: Vec<BioSnapshotReceipt> = stmt
            .query_map(params![fish_id], |r| {
                let kind: FaceCheckEventKind = serde_json::from_str(&r.get::<_, String>(2)?).unwrap_or(FaceCheckEventKind::Heartbeat);
                let tier: IdentityTier = serde_json::from_str(&r.get::<_, String>(3)?).unwrap_or(IdentityTier::Unverified);
                let f_s: String = r.get(4)?;
                let b = f_s.as_bytes();
                let frag = TwoCharFragment::new(b[0] as char, b[1] as char)
                    .unwrap_or_else(|_| TwoCharFragment::new('0', 'a').expect("valid"));
                Ok(BioSnapshotReceipt {
                    receipt_id: r.get(0)?,
                    fish_id: r.get(1)?,
                    event_kind: kind,
                    identity_tier: tier,
                    extracted_fragment: frag,
                    tick_unix_sec: r.get(5)?,
                    pulse_hash: r.get(6)?,
                    occurred_at_ms: r.get(7)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;

        Ok(rows
            .into_iter()
            .filter(|rec| from_ms.is_none_or(|f| rec.occurred_at_ms >= f))
            .filter(|rec| to_ms.is_none_or(|t| rec.occurred_at_ms <= t))
            .filter(|rec| identity_tier.is_none_or(|t| rec.identity_tier == t))
            .collect())
    }

    pub fn upsert_fish_birth_or_heartbeat(&self, bio: &BioPulseTickEvent) -> rusqlite::Result<()> {
        let tier_s = serde_json::to_string(&bio.identity_tier).unwrap_or_else(|_| "\"unverified\"".into());
        self.conn.execute(
            "INSERT INTO fish_registry (fish_id, is_master, identity_tier, born_at_ms, merged_into_fish_id, updated_at_ms)
             VALUES (?1, ?2, ?3, ?4, NULL, ?4)
             ON CONFLICT(fish_id) DO UPDATE SET
               is_master = MAX(fish_registry.is_master, excluded.is_master),
               identity_tier = excluded.identity_tier,
               born_at_ms = MIN(fish_registry.born_at_ms, excluded.born_at_ms),
               updated_at_ms = excluded.updated_at_ms",
            params![bio.fish_id, bio.is_master as i64, tier_s, bio.occurred_at_ms],
        )?;
        Ok(())
    }

    fn resolve_canonical_fish_id(&self, fish_id: &str) -> rusqlite::Result<String> {
        let mut current = fish_id.to_string();
        for _ in 0..16 {
            let parent: Option<Option<String>> = self
                .conn
                .query_row(
                    "SELECT merged_into_fish_id FROM fish_registry WHERE fish_id = ?1",
                    params![&current],
                    |r| r.get(0),
                )
                .optional()?;
            match parent.flatten() {
                Some(next) if next != current => current = next,
                _ => break,
            }
        }
        Ok(current)
    }

    pub fn apply_fish_consumption(
        &self,
        bio: &BioPulseTickEvent,
        tick_unix_sec: i64,
        pulse_hash: &str,
    ) -> rusqlite::Result<Option<ConsumedFishRecord>> {
        let Some(ref peer_id) = bio.consumed_fish_id else { return Ok(None) };
        self.upsert_fish_birth_or_heartbeat(bio)?;

        let peer_born = bio.peer_born_at_ms.unwrap_or(bio.occurred_at_ms);
        let peer_master = bio.peer_is_master.unwrap_or(false);
        self.conn.execute(
            "INSERT OR IGNORE INTO fish_registry (fish_id, is_master, identity_tier, born_at_ms, merged_into_fish_id, updated_at_ms)
             VALUES (?1, ?2, '\"unverified\"', ?3, NULL, ?4)",
            params![peer_id, peer_master as i64, peer_born, bio.occurred_at_ms],
        )?;

        let a_id = self.resolve_canonical_fish_id(&bio.fish_id)?;
        let b_id = self.resolve_canonical_fish_id(peer_id)?;
        if a_id == b_id {
            return Ok(None);
        }

        let (a_master, a_born): (i64, i64) = self.conn.query_row(
            "SELECT is_master, born_at_ms FROM fish_registry WHERE fish_id = ?1",
            params![&a_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let (b_master, b_born): (i64, i64) = self.conn.query_row(
            "SELECT is_master, born_at_ms FROM fish_registry WHERE fish_id = ?1",
            params![&b_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;

        let (winner, loser, reason) = resolve_fish_winner(
            (&a_id, a_master != 0, a_born),
            (&b_id, b_master != 0, b_born),
        );

        self.conn.execute(
            "UPDATE fish_registry SET merged_into_fish_id = ?1, updated_at_ms = ?2 WHERE fish_id = ?3",
            params![winner, bio.occurred_at_ms, loser],
        )?;
        // Re-point any fish previously absorbed by `loser` directly to `winner`
        self.conn.execute(
            "UPDATE fish_consumptions SET winner_fish_id = ?1 WHERE winner_fish_id = ?2",
            params![winner, loser],
        )?;

        let reason_s = serde_json::to_string(&reason).unwrap_or_else(|_| "\"age_precedence\"".into());
        let rec = ConsumedFishRecord {
            consumption_id: format!("eat-{tick_unix_sec}-{}-{}", &winner[..8], &loser[..8]),
            winner_fish_id: winner.to_string(),
            consumed_fish_id: loser.to_string(),
            win_reason: reason,
            tick_unix_sec,
            pulse_hash: pulse_hash.to_string(),
            consumed_at_ms: bio.occurred_at_ms,
        };
        self.conn.execute(
            "INSERT OR IGNORE INTO fish_consumptions (
                 consumption_id, winner_fish_id, consumed_fish_id, win_reason,
                 tick_unix_sec, pulse_hash, consumed_at_ms
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                rec.consumption_id,
                rec.winner_fish_id,
                rec.consumed_fish_id,
                reason_s,
                rec.tick_unix_sec,
                rec.pulse_hash,
                rec.consumed_at_ms
            ],
        )?;
        Ok(Some(rec))
    }

    pub fn get_fish_profile(
        &self,
        requested_fish_id: &str,
        window: FishDietWindow,
        now_ms: i64,
        from_ms: Option<i64>,
        to_ms: Option<i64>,
    ) -> rusqlite::Result<Option<FishProfile>> {
        let canonical = self.resolve_canonical_fish_id(requested_fish_id)?;
        let row: Option<(i64, String, i64)> = self
            .conn
            .query_row(
                "SELECT is_master, identity_tier, born_at_ms FROM fish_registry WHERE fish_id = ?1",
                params![&canonical],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;
        let Some((is_master_i, tier_s, born_at_ms)) = row else { return Ok(None) };
        let identity_tier: IdentityTier =
            serde_json::from_str(&tier_s).unwrap_or(IdentityTier::Unverified);

        let mut c_stmt = self.conn.prepare(
            "SELECT consumption_id, winner_fish_id, consumed_fish_id, win_reason, tick_unix_sec, pulse_hash, consumed_at_ms
             FROM fish_consumptions WHERE winner_fish_id = ?1 ORDER BY consumed_at_ms DESC",
        )?;
        let consumed_fish: Vec<ConsumedFishRecord> = c_stmt
            .query_map(params![&canonical], |r| {
                let wr: FishWinReason = serde_json::from_str(&r.get::<_, String>(3)?).unwrap_or(FishWinReason::AgePrecedence);
                Ok(ConsumedFishRecord {
                    consumption_id: r.get(0)?,
                    winner_fish_id: r.get(1)?,
                    consumed_fish_id: r.get(2)?,
                    win_reason: wr,
                    tick_unix_sec: r.get(4)?,
                    pulse_hash: r.get(5)?,
                    consumed_at_ms: r.get(6)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;

        let w_to = to_ms.unwrap_or(now_ms);
        let w_from = from_ms.unwrap_or_else(|| w_to - window.duration_ms());

        let mut family_ids = vec![canonical.clone()];
        for c in &consumed_fish {
            family_ids.push(c.consumed_fish_id.clone());
        }

        let mut verifications = Vec::new();
        for fid in &family_ids {
            let mut snaps = self.list_fish_snapshots(fid, Some(w_from), Some(w_to), None)?;
            verifications.append(&mut snaps);
        }
        verifications.sort_by(|a, b| b.occurred_at_ms.cmp(&a.occurred_at_ms));

        Ok(Some(FishProfile {
            fish_id: canonical.clone(),
            resolved_from_fish_id: if canonical != requested_fish_id {
                Some(requested_fish_id.to_string())
            } else {
                None
            },
            is_master: is_master_i != 0,
            identity_tier,
            born_at_ms,
            consumed_fish,
            diet: FishDietSummary {
                window,
                from_ms: w_from,
                to_ms: w_to,
                total_verifications: verifications.len(),
                verifications,
            },
        }))
    }

    pub fn record_kraken_alert(&self, a: &KrakenAlert) -> rusqlite::Result<()> {
        let kind_s = serde_json::to_string(&a.kind).unwrap_or_else(|_| "\"honeypot_trip\"".into());
        let sev_s = serde_json::to_string(&a.severity).unwrap_or_else(|_| "\"medium\"".into());
        self.conn.execute(
            "INSERT OR REPLACE INTO kraken_alerts (
                 alert_id, kind, severity, is_simulation, region_name, lat, lon,
                 radius_km, summary, extracted_fragment, detected_at_ms
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                a.alert_id,
                kind_s,
                sev_s,
                a.is_simulation as i64,
                a.region_name,
                a.lat,
                a.lon,
                a.radius_km,
                a.summary,
                a.fragment.as_str(),
                a.detected_at_ms
            ],
        )?;
        Ok(())
    }

    pub fn list_kraken_alerts(
        &self,
        severity: Option<AlertSeverity>,
        include_simulations: bool,
    ) -> rusqlite::Result<Vec<KrakenAlert>> {
        let mut stmt = self.conn.prepare(
            "SELECT alert_id, kind, severity, is_simulation, region_name, lat, lon,
                    radius_km, summary, extracted_fragment, detected_at_ms
             FROM kraken_alerts ORDER BY detected_at_ms DESC LIMIT 100",
        )?;
        let rows: Vec<KrakenAlert> = stmt
            .query_map([], |r| {
                let kind: KrakenKind = serde_json::from_str(&r.get::<_, String>(1)?).unwrap_or(KrakenKind::HoneypotTrip);
                let sev: AlertSeverity = serde_json::from_str(&r.get::<_, String>(2)?).unwrap_or(AlertSeverity::Medium);
                let f_s: String = r.get(9)?;
                let b = f_s.as_bytes();
                let frag = TwoCharFragment::new(b[0] as char, b[1] as char)
                    .unwrap_or_else(|_| TwoCharFragment::new('0', 'a').expect("valid"));
                Ok(KrakenAlert {
                    alert_id: r.get(0)?,
                    kind,
                    severity: sev,
                    is_simulation: r.get::<_, i64>(3)? != 0,
                    region_name: r.get(4)?,
                    lat: r.get(5)?,
                    lon: r.get(6)?,
                    radius_km: r.get(7)?,
                    summary: r.get(8)?,
                    fragment: frag,
                    detected_at_ms: r.get(10)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows
            .into_iter()
            .filter(|a| include_simulations || !a.is_simulation)
            .filter(|a| severity.is_none_or(|s| a.severity == s))
            .collect())
    }

    pub fn upsert_ping_current(&self, p: &PingCurrent) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO ping_currents (target_id, org_group, url, lat, lon, is_up, rtt_ms, tide_height_index, current_knots, last_fragment, probed_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(target_id) DO UPDATE SET
               is_up = excluded.is_up,
               rtt_ms = excluded.rtt_ms,
               tide_height_index = excluded.tide_height_index,
               current_knots = excluded.current_knots,
               last_fragment = excluded.last_fragment,
               probed_at_ms = excluded.probed_at_ms",
            params![
                p.target_id, p.org_group, p.url, p.lat, p.lon,
                p.is_up as i64, p.rtt_ms, p.tide_height_index, p.current_knots,
                p.fragment.as_str(), p.probed_at_ms
            ],
        )?;
        Ok(())
    }

    pub fn list_ping_currents(&self) -> rusqlite::Result<Vec<PingCurrent>> {
        let mut stmt = self.conn.prepare(
            "SELECT target_id, org_group, url, lat, lon, is_up, rtt_ms, tide_height_index, current_knots, last_fragment, probed_at_ms
             FROM ping_currents ORDER BY rtt_ms DESC",
        )?;
        stmt.query_map([], |r| {
            let f_s: String = r.get(9)?;
            let b = f_s.as_bytes();
            let frag = TwoCharFragment::new(b[0] as char, b[1] as char)
                .unwrap_or_else(|_| TwoCharFragment::new('0', 'a').expect("valid"));
            Ok(PingCurrent {
                target_id: r.get(0)?,
                org_group: r.get(1)?,
                url: r.get(2)?,
                lat: r.get(3)?,
                lon: r.get(4)?,
                is_up: r.get::<_, i64>(5)? != 0,
                rtt_ms: r.get(6)?,
                tide_height_index: r.get(7)?,
                current_knots: r.get(8)?,
                fragment: frag,
                probed_at_ms: r.get(10)?,
            })
        })?
        .collect()
    }

    pub fn insert_api_key_hash(&self, key_id: &str, client_name: &str, key_sha256: &str, scopes: &[String], created_at_ms: i64) -> rusqlite::Result<()> {
        let scopes_json = serde_json::to_string(scopes).unwrap_or_else(|_| "[]".into());
        self.conn.execute(
            "INSERT INTO api_keys (key_id, client_name, key_sha256, scopes_json, enabled, created_at_ms)
             VALUES (?1, ?2, ?3, ?4, 1, ?5)",
            params![key_id, client_name, key_sha256, scopes_json, created_at_ms],
        )?;
        Ok(())
    }

    pub fn find_api_key_scopes(&self, key_sha256: &str) -> rusqlite::Result<Option<Vec<String>>> {
        let raw: Option<String> = self
            .conn
            .query_row(
                "SELECT scopes_json FROM api_keys WHERE key_sha256 = ?1 AND enabled = 1",
                params![key_sha256],
                |r| r.get(0),
            )
            .optional()?;
        Ok(raw.map(|s| serde_json::from_str(&s).unwrap_or_default()))
    }

    pub fn dump_all_table_text_for_audit(&self) -> rusqlite::Result<String> {
        let mut dump = String::new();
        for table in [
            "architect_versions",
            "buoys",
            "geographic_accounts",
            "public_pulses",
            "reefs",
            "opportunity_signals",
            "lighthouses",
            "vessel_arrivals",
            "bio_snapshot_receipts",
            "fish_registry",
            "fish_consumptions",
            "kraken_alerts",
            "ping_currents",
            "api_keys",
        ] {
            let sql = format!("SELECT * FROM {table}");
            let mut stmt = self.conn.prepare(&sql)?;
            let cols = stmt.column_count();
            let mut rows = stmt.query([])?;
            while let Some(row) = rows.next()? {
                for i in 0..cols {
                    if let Ok(val) = row.get_ref(i) {
                        dump.push_str(&format!("{val:?} "));
                    }
                }
            }
        }
        Ok(dump)
    }
}
```

Create `crates/digitalterrakey-server/src/state.rs`:
```rust
use crate::storage::PublicStore;
use digitalterrakey_crypto::{architect_v1_spec_sha256_hex, BeaconSigner};
use digitalterrakey_domain::{
    ArchitectVersionManifest, SecurityTier, SpatialPointZoom, StreamTickMessage, TwoCharFragment,
    ARCHITECT_VERSION,
};
use digitalterrakey_ingestors::{seed_default_buoys, seed_default_lighthouses, FaceCheckVerifier, IngestMessage};
use digitalterrakey_wave::WaveEngine;
use rand_core::{OsRng, RngCore};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use subtle::ConstantTimeEq;
use tokio::sync::{broadcast, mpsc, Mutex};
use zeroize::{Zeroize, ZeroizeOnDrop};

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
        let bind_addr = std::env::var("DIGITALTERRAKEY_BIND").unwrap_or_else(|_| "0.0.0.0:8080".into());
        let db_path = std::env::var("DIGITALTERRAKEY_DB_PATH").unwrap_or_else(|_| "digitalterrakey_public.db".into());
        let mut beacon_seed = [0u8; 32];
        if let Ok(hex_seed) = std::env::var("DIGITALTERRAKEY_BEACON_SEED_HEX") {
            if let Ok(bytes) = hex::decode(hex_seed) {
                if bytes.len() == 32 {
                    beacon_seed.copy_from_slice(&bytes);
                }
            }
        }
        if beacon_seed == [0u8; 32] {
            OsRng.fill_bytes(&mut beacon_seed);
        }
        let api_key_sha256_hashes = std::env::var("DIGITALTERRAKEY_API_KEYS")
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| if s.len() == 64 { s.to_lowercase() } else { sha256_hex(s) })
            .collect();
        let allow_anonymous_derive = std::env::var("DIGITALTERRAKEY_ALLOW_ANONYMOUS_DERIVE")
            .map(|v| v == "true" || v == "1")
            .unwrap_or(false);
        let mut facecheck_secrets = HashMap::new();
        if let Ok(raw) = std::env::var("DIGITALTERRAKEY_FACECHECK_SECRETS") {
            for pair in raw.split(',') {
                if let Some((k, v)) = pair.split_once(':') {
                    facecheck_secrets.insert(k.trim().to_string(), v.trim().to_string());
                }
            }
        }
        let enable_live_ingestors = std::env::var("DIGITALTERRAKEY_ENABLE_LIVE_INGESTORS")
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
            notes: "Initial DigitalTerraKey Core Architect release: buoys, 1Hz digital tide wave, FaceCheck bio-heartbeats, zoom security tiers.".into(),
        })?;

        let buoys = seed_default_buoys();
        let wave = WaveEngine::new(buoys);
        for b in wave.buoy_states() {
            store.upsert_buoy(&b)?;
        }
        for lh in seed_default_lighthouses() {
            store.upsert_lighthouse(&lh)?;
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
            last_pulse_hash: Mutex::new([0u8; 32]),
            last_tick: Mutex::new(0),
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
            .any(|expected| bool::from(expected.as_bytes().ct_eq(hashed.as_bytes())))
    }
}
```

Create `crates/digitalterrakey-server/src/ticker.rs`:
```rust
use crate::state::AppState;
use digitalterrakey_crypto::BuoyMerkleTree;
use digitalterrakey_domain::{BioSnapshotReceipt, StreamTickMessage};
use digitalterrakey_ingestors::IngestMessage;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::mpsc::Receiver;
use tokio::task::JoinHandle;
use uuid::Uuid;

fn current_unix_sec() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub async fn run_single_tick(state: &Arc<AppState>, tick_unix_sec: i64) -> StreamTickMessage {
    let prev = *state.last_pulse_hash.lock().await;
    let tick_out = {
        let mut wave = state.wave.lock().await;
        wave.advance_tick(tick_unix_sec, prev)
    };
    let merkle = BuoyMerkleTree::from_buoy_states(&tick_out.buoys);
    let pulse = state.signer.sign_pulse(
        tick_unix_sec,
        prev,
        merkle.root(),
        tick_out.tide_batch_hash,
        tick_out.health_status,
        tick_out.tide_count,
        tick_out.bio_count,
        tick_out.maritime_count,
    );

    if let Ok(bytes) = hex::decode(&pulse.pulse_hash) {
        if bytes.len() == 32 {
            let mut arr = [0u8; 32];
            arr.copy_from_slice(&bytes);
            *state.last_pulse_hash.lock().await = arr;
        }
    }
    *state.last_tick.lock().await = tick_unix_sec;

    {
        let store = state.store.lock().await;
        let _ = store.insert_public_pulse(&pulse, &tick_out.buoys);
        for b in &tick_out.buoys {
            let _ = store.upsert_buoy(b);
        }
        for drop_ev in &tick_out.maritime_events {
            let _ = store.record_vessel_arrival(drop_ev);
        }
        for bio in &tick_out.bio_events {
            let _ = store.upsert_fish_birth_or_heartbeat(bio);
            if bio.event_kind == digitalterrakey_domain::FaceCheckEventKind::Consume {
                let _ = store.apply_fish_consumption(bio, tick_unix_sec, &pulse.pulse_hash);
            }
            let _ = store.record_bio_snapshot_receipt(&BioSnapshotReceipt {
                receipt_id: Uuid::new_v4().to_string(),
                fish_id: bio.fish_id.clone(),
                event_kind: bio.event_kind,
                identity_tier: bio.identity_tier,
                extracted_fragment: bio.fragment.clone(),
                tick_unix_sec,
                pulse_hash: pulse.pulse_hash.clone(),
                occurred_at_ms: bio.occurred_at_ms,
            });
        }
        for alert in &tick_out.kraken_alerts {
            let _ = store.record_kraken_alert(alert);
        }
    }

    // Purge expired forge sessions
    {
        let mut sessions = state.forge_sessions.lock().await;
        sessions.retain(|_, s| s.expires_at_sec >= tick_unix_sec);
    }

    let msg = StreamTickMessage {
        pulse,
        buoys: tick_out.buoys,
        active_waves: tick_out.active_waves,
        bio_events: tick_out.bio_events,
        maritime_events: tick_out.maritime_events,
        kraken_alerts: tick_out.kraken_alerts,
    };
    let _ = state.stream_tx.send(msg.clone());
    msg
}

pub fn spawn_tick_loop(state: Arc<AppState>, mut rx: Receiver<IngestMessage>) -> JoinHandle<()> {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(1));
        loop {
            tokio::select! {
                Some(msg) = rx.recv() => {
                    if let IngestMessage::PingCurrent(pc) = msg {
                        let _ = state.store.lock().await.upsert_ping_current(&pc);
                        let mut wave = state.wave.lock().await;
                        wave.push_tide_event(digitalterrakey_domain::TideEvent {
                            source_kind: digitalterrakey_domain::TideSourceKind::RssAtom,
                            source_id: pc.target_id,
                            lat: Some(pc.lat),
                            lon: Some(pc.lon),
                            fetched_at_ns: (pc.probed_at_ms as u64).saturating_mul(1_000_000),
                            fragment: pc.fragment,
                        });
                    } else {
                        let mut wave = state.wave.lock().await;
                        match msg {
                            IngestMessage::Buoy(t) => wave.upsert_buoy_telemetry(t),
                            IngestMessage::Tide(e) => wave.push_tide_event(e),
                            IngestMessage::Bio(b) => wave.push_bio_event(b),
                            IngestMessage::Maritime(m) => wave.push_maritime_event(m),
                            IngestMessage::Kraken(k) => wave.push_kraken_alert(k),
                            IngestMessage::PingCurrent(_) => {}
                        }
                    }
                }
                _ = interval.tick() => {
                    let tick = current_unix_sec();
                    let _ = run_single_tick(&state, tick).await;
                }
            }
        }
    })
}
```

- [ ] **Step 5: Run tests**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-server`
Expected: Storage + signed tick persistence test PASSES.

- [ ] **Step 6: Commit Task 7**

```bash
git add -- Cargo.toml crates/digitalterrakey-server/Cargo.toml crates/digitalterrakey-server/src/lib.rs crates/digitalterrakey-server/src/storage.rs crates/digitalterrakey-server/src/state.rs crates/digitalterrakey-server/src/ticker.rs
git commit -m "feat(server): add SQLite WAL public store, AppState, and 1Hz tick orchestrator"
```

---

### Task 8: `digitalterrakey-server` Part 2 — Axum REST Routes, OpenAPI 3.1 (`utoipa`), `WS /v1/stream`, Forge, Key Derivation, FaceCheck Webhook & Binary Entrypoint

**Files:**
- Modify: `crates/digitalterrakey-server/src/lib.rs` (expose `routes` and `build_router`)
- Create: `crates/digitalterrakey-server/src/routes/mod.rs`
- Create: `crates/digitalterrakey-server/src/routes/public.rs`
- Create: `crates/digitalterrakey-server/src/routes/stream.rs`
- Create: `crates/digitalterrakey-server/src/routes/forge.rs`
- Create: `crates/digitalterrakey-server/src/routes/keys.rs`
- Create: `crates/digitalterrakey-server/src/routes/lighthouses.rs`
- Create: `crates/digitalterrakey-server/src/routes/threats.rs`
- Create: `crates/digitalterrakey-server/src/routes/insights.rs`
- Create: `crates/digitalterrakey-server/src/routes/ingest.rs`
- Create: `crates/digitalterrakey-server/src/main.rs`
- Create: `crates/digitalterrakey-server/tests/api_integration.rs`

**Interfaces:**
- Consumes: `crate::state::*`, `crate::storage::*`, `crate::ticker::*`, `digitalterrakey_domain::*`, `digitalterrakey_crypto::*`, `digitalterrakey_wave::*`, `digitalterrakey_ingestors::*`
- Produces:
  - `digitalterrakey_server::build_router(state: Arc<AppState>) -> axum::Router`
  - All HTTP/WS endpoints defined in Section 6.1 of the spec:
    - `GET /.well-known/digitalterrakey.json`
    - `GET /v1/architect/versions`
    - `GET /v1/openapi.json`
    - `GET /v1/health`
    - `GET /v1/buoys`
    - `GET /v1/lighthouses`
    - `POST /v1/lighthouses/{lighthouse_id}/dock`
    - `GET /v1/lighthouses/{lighthouse_id}/arrivals`
    - `GET /v1/fish/{fish_id}/snapshots`
    - `GET /v1/fish/{fish_id}/profile`
    - `GET /v1/beacon/latest`
    - `GET /v1/beacon/{tick}`
    - `GET /v1/beacon/{tick}/proof/{buoy_id}`
    - `GET /v1/stream` (WebSocket upgrade)
    - `POST /v1/forge/session`
    - `POST /v1/forge/{id}/pick`
    - `POST /v1/forge/{id}/finalize`
    - `POST /v1/keys/derive`
    - `POST /v1/accounts/events`
    - `POST /v1/ingest/facecheck/pulse`
    - `GET /v1/reefs`

- [ ] **Step 1: Write failing end-to-end integration test `crates/digitalterrakey-server/tests/api_integration.rs`**

Create `crates/digitalterrakey-server/tests/api_integration.rs`:
```rust
use axum::body::Body;
use axum::http::{Request, StatusCode};
use digitalterrakey_crypto::{verify_merkle_proof, verify_public_pulse};
use digitalterrakey_domain::*;
use digitalterrakey_server::build_router;
use digitalterrakey_server::state::{AppConfig, AppState};
use digitalterrakey_server::ticker::run_single_tick;
use hmac::{Hmac, Mac};
use serde_json::Value;
use sha2::Sha256;
use tower::ServiceExt;

async fn body_json(resp: axum::response::Response) -> Value {
    let bytes = axum::body::to_bytes(resp.into_body(), 1024 * 1024).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn end_to_end_beacon_proof_forge_derive_facecheck_and_fail_closed() {
    let state = AppState::new(AppConfig::in_memory_for_test()).unwrap();
    let tick_msg = run_single_tick(&state, 1_700_000_010).await;
    let app = build_router(state.clone());

    // 1. Discovery & OpenAPI 3.1
    let well_known = app
        .clone()
        .oneshot(Request::get("/.well-known/digitalterrakey.json").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(well_known.status(), StatusCode::OK);
    let wk_json = body_json(well_known).await;
    assert_eq!(wk_json["architect_version"], ARCHITECT_VERSION);
    let pub_key_hex = wk_json["beacon_public_key_hex"].as_str().unwrap().to_string();

    let openapi = app
        .clone()
        .oneshot(Request::get("/v1/openapi.json").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(openapi.status(), StatusCode::OK);

    // 2. Latest beacon + Ed25519 signature + Merkle inclusion proof
    let latest = app
        .clone()
        .oneshot(Request::get("/v1/beacon/latest").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(latest.status(), StatusCode::OK);
    let pulse: PublicPulse = serde_json::from_value(body_json(latest).await).unwrap();
    verify_public_pulse(&pulse, &pub_key_hex).unwrap();

    let buoy_id = &tick_msg.buoys[0].buoy_id;
    let proof_resp = app
        .clone()
        .oneshot(
            Request::get(format!("/v1/beacon/{}/proof/{}", pulse.tick_unix_sec, buoy_id))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(proof_resp.status(), StatusCode::OK);
    let proof: MerkleInclusionProof = serde_json::from_value(body_json(proof_resp).await).unwrap();
    assert!(verify_merkle_proof(&proof));

    // 3. Programmatic key derivation (T4 face-to-face 512-bit + auth enforcement)
    let unauth = app
        .clone()
        .oneshot(
            Request::post("/v1/keys/derive")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"lat":20.65,"lon":-103.35,"zoom":26.0,"format":"raw_seed"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(unauth.status(), StatusCode::UNAUTHORIZED);

    let derived = app
        .clone()
        .oneshot(
            Request::post("/v1/keys/derive")
                .header("content-type", "application/json")
                .header("x-api-key", "test-api-key")
                .body(Body::from(r#"{"lat":20.6597,"lon":-103.3496,"zoom":26.0,"format":"raw_seed"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(derived.status(), StatusCode::OK);
    let env: DerivedKeyEnvelope = serde_json::from_value(body_json(derived).await).unwrap();
    assert_eq!(env.security_tier, SecurityTier::T4FaceToFace);
    assert_eq!(env.output_bits, 512);

    // 4. Interactive second-by-second forge flow
    let sess_resp = app
        .clone()
        .oneshot(Request::post("/v1/forge/session").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(sess_resp.status(), StatusCode::CREATED);
    let sess_json = body_json(sess_resp).await;
    let sid = sess_json["session_id"].as_str().unwrap();
    let token = sess_json["session_token"].as_str().unwrap();

    let pick_resp = app
        .clone()
        .oneshot(
            Request::post(format!("/v1/forge/{sid}/pick"))
                .header("content-type", "application/json")
                .header("x-forge-token", token)
                .body(Body::from(r#"{"lat":20.6597,"lon":-103.3496,"zoom":15.5}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(pick_resp.status(), StatusCode::OK);

    let fin_resp = app
        .clone()
        .oneshot(
            Request::post(format!("/v1/forge/{sid}/finalize"))
                .header("content-type", "application/json")
                .header("x-forge-token", token)
                .body(Body::from(r#"{"format":"bip39"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(fin_resp.status(), StatusCode::OK);
    let forged: DerivedKeyEnvelope = serde_json::from_value(body_json(fin_resp).await).unwrap();
    assert_eq!(forged.security_tier, SecurityTier::T3Reef);
    assert_eq!(forged.secret_material.split_whitespace().count(), 24);

    // 5. FaceCheck HMAC webhook + snapshot receipt lookup by fish_id, date range, and kyc_id_verified tier
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let fish_id = "a".repeat(64);
    let fc_body = format!(
        r#"{{"fish_id":"{}","event_kind":"birth","identity_tier":"kyc_id_verified","event_hash":"fc-e2e-1","occurred_at_ms":{}}}"#,
        fish_id,
        now * 1000
    );
    let mut mac = Hmac::<Sha256>::new_from_slice(b"test-fc-secret").unwrap();
    mac.update(now.to_string().as_bytes());
    mac.update(b".");
    mac.update(fc_body.as_bytes());
    let sig = hex::encode(mac.finalize().into_bytes());

    let fc_resp = app
        .clone()
        .oneshot(
            Request::post("/v1/ingest/facecheck/pulse")
                .header("content-type", "application/json")
                .header("x-facecheck-key-id", "fc-test")
                .header("x-facecheck-timestamp", now.to_string())
                .header("x-facecheck-signature", sig)
                .body(Body::from(fc_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(fc_resp.status(), StatusCode::ACCEPTED);

    // 5b. Lighthouse maritime/customs docking + arrival history
    let dock_resp = app
        .clone()
        .oneshot(
            Request::post("/v1/lighthouses/LH-MXZLO/dock")
                .header("content-type", "application/json")
                .header("x-api-key", "test-api-key")
                .body(Body::from(
                    r#"{"vessel_ref":"MMSI-345001234","drop_kind":"customs_clearance","customs_ref_hash":"aaaa1111","payload_digest_hex":"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(dock_resp.status(), StatusCode::ACCEPTED);

    // Drain ingest channel into wave engine and advance a tick to persist receipts & arrivals
    if let Some(mut rx) = state.ingest_rx.lock().await.take() {
        while let Ok(msg) = rx.try_recv() {
            let mut w = state.wave.lock().await;
            match msg {
                digitalterrakey_ingestors::IngestMessage::Buoy(t) => w.upsert_buoy_telemetry(t),
                digitalterrakey_ingestors::IngestMessage::Tide(e) => w.push_tide_event(e),
                digitalterrakey_ingestors::IngestMessage::Bio(b) => w.push_bio_event(b),
                digitalterrakey_ingestors::IngestMessage::Maritime(m) => w.push_maritime_event(m),
                digitalterrakey_ingestors::IngestMessage::Kraken(k) => w.push_kraken_alert(k),
                digitalterrakey_ingestors::IngestMessage::PingCurrent(_) => {}
            }
        }
    }
    let _ = run_single_tick(&state, now + 1).await;

    let arrivals = app
        .clone()
        .oneshot(Request::get("/v1/lighthouses/LH-MXZLO/arrivals").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(arrivals.status(), StatusCode::OK);
    assert_eq!(body_json(arrivals).await.as_array().unwrap().len(), 1);

    let snaps = app
        .clone()
        .oneshot(
            Request::get(format!(
                "/v1/fish/{fish_id}/snapshots?from_ms={}&to_ms={}&identity_tier=kyc_id_verified",
                (now - 10) * 1000,
                (now + 10) * 1000
            ))
            .body(Body::empty())
            .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(snaps.status(), StatusCode::OK);
    assert_eq!(body_json(snaps).await.as_array().unwrap().len(), 1);

    // 5c. Fish consumption ("un pez se come a otro pez": Master younger absorbs older non-master)
    let master_fish = "b".repeat(64);
    let consume_body = format!(
        r#"{{"fish_id":"{}","event_kind":"consume","identity_tier":"kyc_id_verified","is_master":true,"consumed_fish_id":"{}","peer_is_master":false,"peer_born_at_ms":{},"event_hash":"fc-e2e-consume-1","occurred_at_ms":{}}}"#,
        master_fish,
        fish_id,
        (now - 500) * 1000,
        (now + 1) * 1000
    );
    let mut mac2 = Hmac::<Sha256>::new_from_slice(b"test-fc-secret").unwrap();
    mac2.update(now.to_string().as_bytes());
    mac2.update(b".");
    mac2.update(consume_body.as_bytes());
    let sig2 = hex::encode(mac2.finalize().into_bytes());
    let consume_resp = app
        .clone()
        .oneshot(
            Request::post("/v1/ingest/facecheck/pulse")
                .header("content-type", "application/json")
                .header("x-facecheck-key-id", "fc-test")
                .header("x-facecheck-timestamp", now.to_string())
                .header("x-facecheck-signature", sig2)
                .body(Body::from(consume_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(consume_resp.status(), StatusCode::ACCEPTED);
    // Note: in this test ingest_rx was moved earlier, so push directly via wave engine for deterministic tick check
    {
        let mut w = state.wave.lock().await;
        w.push_bio_event(BioPulseTickEvent {
            fish_id: master_fish.clone(),
            event_kind: FaceCheckEventKind::Consume,
            identity_tier: IdentityTier::KycIdVerified,
            is_master: true,
            consumed_fish_id: Some(fish_id.clone()),
            peer_is_master: Some(false),
            peer_born_at_ms: Some((now - 500) * 1000),
            fragment: TwoCharFragment::new('5', 'e').unwrap(),
            coarse_region: None,
            occurred_at_ms: (now + 1) * 1000,
        });
    }
    let _ = run_single_tick(&state, now + 2).await;

    let prof_resp = app
        .clone()
        .oneshot(
            Request::get(format!("/v1/fish/{fish_id}/profile?window=day"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(prof_resp.status(), StatusCode::OK);
    let prof: FishProfile = serde_json::from_value(body_json(prof_resp).await).unwrap();
    assert_eq!(prof.fish_id, master_fish);
    assert_eq!(prof.consumed_fish.len(), 1);
    assert_eq!(prof.consumed_fish[0].win_reason, FishWinReason::MasterPrecedence);
    assert!(prof.diet.total_verifications >= 2);

    // 5d. In-game player probe scanning nearby businesses (both without FaceCheck and logged-in with FaceCheck)
    let probe_anon = app
        .clone()
        .oneshot(
            Request::post("/v1/probe/scan")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"lat":20.6597,"lon":-103.3496,"zoom":22.0,"radius_m":500,"discovered_places":[{"place_id":"poi-cafe-gdl-1","name":"Cafe Sin Web","lat":20.6598,"lon":-103.3495,"has_website":false,"has_app":false}]}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(probe_anon.status(), StatusCode::OK);
    let scan_anon: ProbeScanResponse = serde_json::from_value(body_json(probe_anon).await).unwrap();
    assert_eq!(scan_anon.probe_identity_state, ProbeIdentityState::AnonymousDigital);
    assert_eq!(scan_anon.places.len(), 1);
    assert!(scan_anon.places[0].niche_alert);
    digitalterrakey_crypto::verify_place_signature(
        &scan_anon.places[0].place_hash_hex,
        &scan_anon.places[0].signature_hex,
        &pub_key_hex,
    )
    .unwrap();

    let probe_fc = app
        .clone()
        .oneshot(
            Request::post("/v1/probe/scan")
                .header("content-type", "application/json")
                .body(Body::from(format!(
                    r#"{{"lat":20.6597,"lon":-103.3496,"zoom":22.0,"radius_m":500,"actor_fish_id":"{fish_id}"}}"#
                )))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(probe_fc.status(), StatusCode::OK);
    let scan_fc: ProbeScanResponse = serde_json::from_value(body_json(probe_fc).await).unwrap();
    assert_eq!(scan_fc.probe_identity_state, ProbeIdentityState::FacecheckKycVerified);
    assert_eq!(scan_fc.resolved_fish_id.as_deref(), Some(master_fish.as_str()));

    // 5e. Defensive honeypot event + simulated Kraken outage drill + alerts feed
    let hp_resp = app
        .clone()
        .oneshot(
            Request::post("/v1/threat/honeypot")
                .header("content-type", "application/json")
                .header("x-api-key", "test-api-key")
                .body(Body::from(
                    r#"{"sensor_id":"fc-hp-gdl-01","region_name":"MX-West","lat":20.66,"lon":-103.35,"attack_vector":"credential_stuffing","source_asn":"AS64512","payload_digest_hex":"abcd1234","severity":"high"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(hp_resp.status(), StatusCode::ACCEPTED);

    let sim_resp = app
        .clone()
        .oneshot(
            Request::post("/v1/threat/kraken/simulate")
                .header("content-type", "application/json")
                .header("x-api-key", "test-api-key")
                .body(Body::from(
                    r#"{"region_name":"North-Atlantic-Cable","lat":45.0,"lon":-30.0,"radius_km":1200,"severity":"critical","summary":"Simulated BGP outage drill"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(sim_resp.status(), StatusCode::ACCEPTED);

    let alerts_real_only = app
        .clone()
        .oneshot(Request::get("/v1/threat/alerts?include_simulations=false").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(alerts_real_only.status(), StatusCode::OK);
    assert_eq!(body_json(alerts_real_only).await.as_array().unwrap().len(), 1);

    // 5f. Scoped commercial Data API Key + Heatmap & Top-5 Places Insights
    let key_resp = app
        .clone()
        .oneshot(
            Request::post("/v1/data/api-keys")
                .header("content-type", "application/json")
                .header("x-api-key", "test-api-key")
                .body(Body::from(
                    r#"{"client_name":"VallartaAnalytics","scopes":["heatmap_insights"]}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(key_resp.status(), StatusCode::CREATED);
    let issued: IssuedApiKeyResponse = serde_json::from_value(body_json(key_resp).await).unwrap();

    let top_resp = app
        .clone()
        .oneshot(
            Request::get("/v1/insights/top-places?lat=20.6597&lon=-103.3496&radius_km=10&limit=5")
                .header("x-api-key", &issued.api_key_once)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(top_resp.status(), StatusCode::OK);
    assert_eq!(body_json(top_resp).await.as_array().unwrap().len(), 1);

    let hm_resp = app
        .clone()
        .oneshot(
            Request::get("/v1/insights/heatmap?zoom=14")
                .header("x-api-key", &issued.api_key_once)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(hm_resp.status(), StatusCode::OK);
    assert!(!body_json(hm_resp).await.as_array().unwrap().is_empty());

    // 6. Fail-closed 503 when EntropyHealth is Halted
    state.wave.lock().await.set_os_rng_ok(false);
    let _ = run_single_tick(&state, now + 3).await;
    let halted = app
        .oneshot(
            Request::post("/v1/keys/derive")
                .header("content-type", "application/json")
                .header("x-api-key", "test-api-key")
                .body(Body::from(r#"{"lat":20.65,"lon":-103.35,"zoom":10.0,"format":"raw_seed"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(halted.status(), StatusCode::SERVICE_UNAVAILABLE);
    let err = body_json(halted).await;
    assert_eq!(err["error_code"], "ENTROPY_HALTED");
}
```

- [ ] **Step 2: Add `tower = { version = "0.5", features = ["util"] }` to `[dev-dependencies]` of `crates/digitalterrakey-server/Cargo.toml` and run test to confirm failure**

Add to `crates/digitalterrakey-server/Cargo.toml`:
```toml
[dev-dependencies]
tower = { version = "0.5", features = ["util"] }
hmac.workspace = true
```
Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-server --test api_integration`
Expected: FAIL because `build_router` and `routes/` do not exist yet.

- [ ] **Step 3: Implement `routes/mod.rs`, `routes/public.rs`, `routes/stream.rs`, `routes/forge.rs`, `routes/keys.rs`, `routes/ingest.rs`, `lib.rs`, and `main.rs`**

Create `crates/digitalterrakey-server/src/routes/mod.rs`:
```rust
pub mod forge;
pub mod ingest;
pub mod insights;
pub mod keys;
pub mod lighthouses;
pub mod public;
pub mod stream;
pub mod threats;

use crate::state::AppState;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use digitalterrakey_domain::{ApiErrorBody, ARCHITECT_VERSION};
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use utoipa::OpenApi;
use uuid::Uuid;

pub struct HttpError {
    pub status: StatusCode,
    pub code: &'static str,
    pub message: String,
}

impl HttpError {
    pub fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status,
            code,
            message: message.into(),
        }
    }
}

impl IntoResponse for HttpError {
    fn into_response(self) -> Response {
        let body = ApiErrorBody {
            error_code: self.code.to_string(),
            message: self.message,
            architect_version: ARCHITECT_VERSION.to_string(),
            request_id: Uuid::new_v4().to_string(),
        };
        (self.status, Json(body)).into_response()
    }
}

#[derive(OpenApi)]
#[openapi(
    info(title = "DigitalTerraKey Core API", version = "1.0.0"),
    paths(
        public::well_known,
        public::architect_versions,
        public::health,
        public::buoys,
        public::beacon_latest,
        public::beacon_by_tick,
        public::beacon_proof,
        public::list_reefs,
        public::probe_scan,
        public::list_fish_snapshots,
        public::get_fish_profile,
        lighthouses::list_lighthouses,
        lighthouses::dock_at_lighthouse,
        lighthouses::list_lighthouse_arrivals,
        threats::ingest_honeypot,
        threats::simulate_kraken,
        threats::list_threat_alerts,
        insights::list_ping_currents,
        insights::get_heatmap,
        insights::get_top_places,
        insights::issue_data_api_key,
        keys::derive_key,
        forge::create_session,
        forge::pick_digit,
        forge::finalize_session,
        ingest::ingest_account_event,
        ingest::ingest_facecheck_pulse,
    )
)]
pub struct ApiDoc;

pub fn build_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/.well-known/digitalterrakey.json", get(public::well_known))
        .route("/v1/architect/versions", get(public::architect_versions))
        .route("/v1/openapi.json", get(public::openapi_json))
        .route("/v1/health", get(public::health))
        .route("/v1/buoys", get(public::buoys))
        .route("/v1/lighthouses", get(lighthouses::list_lighthouses))
        .route("/v1/lighthouses/{lighthouse_id}/dock", post(lighthouses::dock_at_lighthouse))
        .route("/v1/lighthouses/{lighthouse_id}/arrivals", get(lighthouses::list_lighthouse_arrivals))
        .route("/v1/threat/honeypot", post(threats::ingest_honeypot))
        .route("/v1/threat/kraken/simulate", post(threats::simulate_kraken))
        .route("/v1/threat/alerts", get(threats::list_threat_alerts))
        .route("/v1/ping/currents", get(insights::list_ping_currents))
        .route("/v1/insights/heatmap", get(insights::get_heatmap))
        .route("/v1/insights/top-places", get(insights::get_top_places))
        .route("/v1/data/api-keys", post(insights::issue_data_api_key))
        .route("/v1/fish/{fish_id}/snapshots", get(public::list_fish_snapshots))
        .route("/v1/fish/{fish_id}/profile", get(public::get_fish_profile))
        .route("/v1/beacon/latest", get(public::beacon_latest))
        .route("/v1/beacon/{tick}", get(public::beacon_by_tick))
        .route("/v1/beacon/{tick}/proof/{buoy_id}", get(public::beacon_proof))
        .route("/v1/reefs", get(public::list_reefs))
        .route("/v1/probe/scan", post(public::probe_scan))
        .route("/v1/stream", get(stream::ws_stream))
        .route("/v1/forge/session", post(forge::create_session))
        .route("/v1/forge/{id}/pick", post(forge::pick_digit))
        .route("/v1/forge/{id}/finalize", post(forge::finalize_session))
        .route("/v1/keys/derive", post(keys::derive_key))
        .route("/v1/accounts/events", post(ingest::ingest_account_event))
        .route("/v1/ingest/facecheck/pulse", post(ingest::ingest_facecheck_pulse))
        .layer(CorsLayer::permissive())
        .with_state(state)
}
```

Create `crates/digitalterrakey-server/src/routes/public.rs`:
```rust
use crate::routes::{ApiDoc, HttpError};
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use digitalterrakey_crypto::{architect_v1_spec_sha256_hex, BuoyMerkleTree};
use digitalterrakey_domain::{
    ArchitectVersionManifest, BioSnapshotReceipt, BuoyTickState, EcosystemKind, EntropyHealth,
    FishDietWindow, FishProfile, IdentityTier, MerkleInclusionProof, PresenceState,
    ProbeIdentityState, ProbeScanResponse, ProbedPlaceInput, PublicPulse, ReefEcosystem,
    SignedPlaceBeacon, SpatialPointZoom, TideEvent, TideSourceKind, WaterType, ARCHITECT_VERSION,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use utoipa::{OpenApi, ToSchema};

#[derive(Serialize, ToSchema)]
pub struct WellKnownResponse {
    pub architect_version: String,
    pub spec_sha256: String,
    pub beacon_public_key_hex: String,
    pub stream_ws: String,
    pub openapi: String,
}

#[derive(Serialize, ToSchema)]
pub struct HealthResponse {
    pub architect_version: String,
    pub entropy_health: EntropyHealth,
    pub active_buoys: usize,
    pub last_tick_unix_sec: i64,
}

#[derive(Deserialize)]
pub struct ReefQuery {
    pub water_type: Option<WaterType>,
    pub ecosystem_kind: Option<EcosystemKind>,
    pub presence_state: Option<PresenceState>,
}

#[derive(Deserialize)]
pub struct FishSnapshotQuery {
    pub from_ms: Option<i64>,
    pub to_ms: Option<i64>,
    pub identity_tier: Option<IdentityTier>,
}

#[derive(Deserialize)]
pub struct FishProfileQuery {
    pub window: Option<FishDietWindow>,
    pub from_ms: Option<i64>,
    pub to_ms: Option<i64>,
}

#[utoipa::path(get, path = "/.well-known/digitalterrakey.json", responses((status = 200, body = WellKnownResponse)))]
pub async fn well_known(State(state): State<Arc<AppState>>) -> Json<WellKnownResponse> {
    Json(WellKnownResponse {
        architect_version: ARCHITECT_VERSION.to_string(),
        spec_sha256: architect_v1_spec_sha256_hex(),
        beacon_public_key_hex: state.signer.public_key_hex(),
        stream_ws: "/v1/stream".into(),
        openapi: "/v1/openapi.json".into(),
    })
}

pub async fn openapi_json() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}

#[utoipa::path(get, path = "/v1/architect/versions", responses((status = 200, body = Vec<ArchitectVersionManifest>)))]
pub async fn architect_versions(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<ArchitectVersionManifest>>, HttpError> {
    let list = state
        .store
        .lock()
        .await
        .list_architect_versions()
        .map_err(|e| HttpError::new(StatusCode::INTERNAL_SERVER_ERROR, "DB_ERROR", e.to_string()))?;
    Ok(Json(list))
}

#[utoipa::path(get, path = "/v1/health", responses((status = 200, body = HealthResponse)))]
pub async fn health(State(state): State<Arc<AppState>>) -> Json<HealthResponse> {
    let wave = state.wave.lock().await;
    let last_tick = *state.last_tick.lock().await;
    Json(HealthResponse {
        architect_version: ARCHITECT_VERSION.to_string(),
        entropy_health: wave.current_health(),
        active_buoys: wave.buoy_states().len(),
        last_tick_unix_sec: last_tick,
    })
}

#[utoipa::path(get, path = "/v1/buoys", responses((status = 200, body = Vec<BuoyTickState>)))]
pub async fn buoys(State(state): State<Arc<AppState>>) -> Json<Vec<BuoyTickState>> {
    Json(state.wave.lock().await.buoy_states())
}

#[utoipa::path(get, path = "/v1/beacon/latest", responses((status = 200, body = PublicPulse)))]
pub async fn beacon_latest(State(state): State<Arc<AppState>>) -> Result<Json<PublicPulse>, HttpError> {
    let pulse = state
        .store
        .lock()
        .await
        .get_latest_pulse()
        .map_err(|e| HttpError::new(StatusCode::INTERNAL_SERVER_ERROR, "DB_ERROR", e.to_string()))?
        .ok_or_else(|| HttpError::new(StatusCode::NOT_FOUND, "NO_PULSE_YET", "no public pulse emitted yet"))?;
    Ok(Json(pulse))
}

#[utoipa::path(get, path = "/v1/beacon/{tick}", responses((status = 200, body = PublicPulse)))]
pub async fn beacon_by_tick(
    State(state): State<Arc<AppState>>,
    Path(tick): Path<i64>,
) -> Result<Json<PublicPulse>, HttpError> {
    let (pulse, _) = state
        .store
        .lock()
        .await
        .get_pulse_and_leaves(tick)
        .map_err(|e| HttpError::new(StatusCode::INTERNAL_SERVER_ERROR, "DB_ERROR", e.to_string()))?
        .ok_or_else(|| HttpError::new(StatusCode::NOT_FOUND, "PULSE_NOT_FOUND", "tick not found"))?;
    Ok(Json(pulse))
}

#[utoipa::path(get, path = "/v1/beacon/{tick}/proof/{buoy_id}", responses((status = 200, body = MerkleInclusionProof)))]
pub async fn beacon_proof(
    State(state): State<Arc<AppState>>,
    Path((tick, buoy_id)): Path<(i64, String)>,
) -> Result<Json<MerkleInclusionProof>, HttpError> {
    let (_, leaves) = state
        .store
        .lock()
        .await
        .get_pulse_and_leaves(tick)
        .map_err(|e| HttpError::new(StatusCode::INTERNAL_SERVER_ERROR, "DB_ERROR", e.to_string()))?
        .ok_or_else(|| HttpError::new(StatusCode::NOT_FOUND, "PULSE_NOT_FOUND", "tick not found"))?;
    let tree = BuoyMerkleTree::from_buoy_states(&leaves);
    let proof = tree
        .proof_for_buoy(tick, &buoy_id)
        .ok_or_else(|| HttpError::new(StatusCode::NOT_FOUND, "BUOY_NOT_IN_TICK", "buoy not in pulse"))?;
    Ok(Json(proof))
}

#[utoipa::path(get, path = "/v1/reefs", responses((status = 200, body = Vec<ReefEcosystem>)))]
pub async fn list_reefs(
    State(state): State<Arc<AppState>>,
    Query(q): Query<ReefQuery>,
) -> Result<Json<Vec<ReefEcosystem>>, HttpError> {
    let reefs = state
        .store
        .lock()
        .await
        .list_reefs(q.water_type, q.ecosystem_kind, q.presence_state)
        .map_err(|e| HttpError::new(StatusCode::INTERNAL_SERVER_ERROR, "DB_ERROR", e.to_string()))?;
    Ok(Json(reefs))
}

#[utoipa::path(get, path = "/v1/fish/{fish_id}/snapshots", responses((status = 200, body = Vec<BioSnapshotReceipt>)))]
pub async fn list_fish_snapshots(
    State(state): State<Arc<AppState>>,
    Path(fish_id): Path<String>,
    Query(q): Query<FishSnapshotQuery>,
) -> Result<Json<Vec<BioSnapshotReceipt>>, HttpError> {
    if fish_id.len() != 64 || !fish_id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(HttpError::new(
            StatusCode::BAD_REQUEST,
            "INVALID_FISH_ID",
            "expected pseudonymized 64-char lowercase hex fish_id",
        ));
    }
    let snaps = state
        .store
        .lock()
        .await
        .list_fish_snapshots(&fish_id, q.from_ms, q.to_ms, q.identity_tier)
        .map_err(|e| HttpError::new(StatusCode::INTERNAL_SERVER_ERROR, "DB_ERROR", e.to_string()))?;
    Ok(Json(snaps))
}

#[derive(Deserialize, ToSchema)]
pub struct ProbeScanRequest {
    pub lat: f64,
    pub lon: f64,
    pub zoom: f64,
    #[serde(default = "default_radius_m")]
    pub radius_m: f64,
    #[serde(default)]
    pub actor_fish_id: Option<String>,
    #[serde(default)]
    pub discovered_places: Vec<ProbedPlaceInput>,
}

fn default_radius_m() -> f64 {
    500.0
}

#[utoipa::path(post, path = "/v1/probe/scan", request_body = ProbeScanRequest, responses((status = 200, body = ProbeScanResponse)))]
pub async fn probe_scan(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ProbeScanRequest>,
) -> Result<Json<ProbeScanResponse>, HttpError> {
    let pt = SpatialPointZoom::new(req.lat, req.lon, req.zoom)
        .map_err(|e| HttpError::new(StatusCode::BAD_REQUEST, "INVALID_COORDINATES", e.to_string()))?;
    let radius_m = req.radius_m.clamp(10.0, 50_000.0);
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let now_ns = (now_ms as u64).saturating_mul(1_000_000);

    let (probe_identity_state, resolved_fish_id) = match req.actor_fish_id {
        Some(ref fid) if fid.len() == 64 && fid.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) => {
            let store = state.store.lock().await;
            match store.get_fish_profile(fid, FishDietWindow::Day, now_ms, None, None) {
                Ok(Some(prof)) => {
                    let st = match prof.identity_tier {
                        IdentityTier::KycIdVerified => ProbeIdentityState::FacecheckKycVerified,
                        IdentityTier::BiometricOnly => ProbeIdentityState::FacecheckBiometric,
                        IdentityTier::Unverified => ProbeIdentityState::AnonymousDigital,
                    };
                    (st, Some(prof.fish_id))
                }
                _ => (ProbeIdentityState::AnonymousDigital, None),
            }
        }
        _ => (ProbeIdentityState::AnonymousDigital, None),
    };

    {
        let store = state.store.lock().await;
        for p in &req.discovered_places {
            let _ = store.upsert_probed_reef(&p.place_id, &p.name, p.lat, p.lon, p.has_website, p.has_app, now_ms);
        }
    }

    let reefs = state
        .store
        .lock()
        .await
        .list_reefs(None, None, None)
        .map_err(|e| HttpError::new(StatusCode::INTERNAL_SERVER_ERROR, "DB_ERROR", e.to_string()))?;
    let tick = *state.last_tick.lock().await;
    let pulse_hash = *state.last_pulse_hash.lock().await;

    let mut out = Vec::new();
    for r in reefs {
        let dist_m = digitalterrakey_wave::haversine_km(pt.lat, pt.lon, r.lat, r.lon) * 1000.0;
        if dist_m > radius_m {
            continue;
        }
        let qk = digitalterrakey_wave::encode_quadkey(r.lat, r.lon, pt.zoom);
        let (digest, frag, sig_hex) =
            state
                .signer
                .sign_place_probe(&r.reef_id, &r.name, qk, r.presence_state, tick, &pulse_hash);
        let _ = state.ingest_tx.try_send(digitalterrakey_ingestors::IngestMessage::Tide(TideEvent {
            source_kind: TideSourceKind::PlayerProbe,
            source_id: r.reef_id.clone(),
            lat: Some(r.lat),
            lon: Some(r.lon),
            fetched_at_ns: now_ns,
            fragment: frag.clone(),
        }));
        out.push(SignedPlaceBeacon {
            place_id: r.reef_id,
            name: r.name,
            lat: r.lat,
            lon: r.lon,
            distance_m: dist_m,
            quadkey: qk,
            presence_state: r.presence_state,
            niche_alert: r.presence_state == PresenceState::PhysicalOnly,
            architect_version: ARCHITECT_VERSION.to_string(),
            tick_unix_sec: tick,
            place_hash_hex: hex::encode(digest),
            fragment: frag,
            signature_hex: sig_hex,
        });
    }
    out.sort_by(|a, b| a.distance_m.total_cmp(&b.distance_m));
    Ok(Json(ProbeScanResponse {
        probe_identity_state,
        resolved_fish_id,
        places: out,
    }))
}

#[utoipa::path(get, path = "/v1/fish/{fish_id}/profile", responses((status = 200, body = FishProfile)))]
pub async fn get_fish_profile(
    State(state): State<Arc<AppState>>,
    Path(fish_id): Path<String>,
    Query(q): Query<FishProfileQuery>,
) -> Result<Json<FishProfile>, HttpError> {
    if fish_id.len() != 64 || !fish_id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(HttpError::new(
            StatusCode::BAD_REQUEST,
            "INVALID_FISH_ID",
            "expected pseudonymized 64-char lowercase hex fish_id",
        ));
    }
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let window = q.window.unwrap_or(FishDietWindow::Day);
    let profile = state
        .store
        .lock()
        .await
        .get_fish_profile(&fish_id, window, now_ms, q.from_ms, q.to_ms)
        .map_err(|e| HttpError::new(StatusCode::INTERNAL_SERVER_ERROR, "DB_ERROR", e.to_string()))?
        .ok_or_else(|| HttpError::new(StatusCode::NOT_FOUND, "FISH_NOT_FOUND", "fish_id not found"))?;
    Ok(Json(profile))
}
```

Create `crates/digitalterrakey-server/src/routes/lighthouses.rs`:
```rust
use crate::routes::ingest::IngestAck;
use crate::routes::HttpError;
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use digitalterrakey_crypto::compute_maritime_drop_fragment;
use digitalterrakey_domain::{Lighthouse, LighthouseDropEvent, VesselDockPayload};
use digitalterrakey_ingestors::IngestMessage;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

#[utoipa::path(get, path = "/v1/lighthouses", responses((status = 200, body = Vec<Lighthouse>)))]
pub async fn list_lighthouses(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Lighthouse>>, HttpError> {
    let list = state
        .store
        .lock()
        .await
        .list_lighthouses()
        .map_err(|e| HttpError::new(StatusCode::INTERNAL_SERVER_ERROR, "DB_ERROR", e.to_string()))?;
    Ok(Json(list))
}

#[utoipa::path(post, path = "/v1/lighthouses/{lighthouse_id}/dock", request_body = VesselDockPayload, responses((status = 202, body = IngestAck)))]
pub async fn dock_at_lighthouse(
    State(state): State<Arc<AppState>>,
    Path(lighthouse_id): Path<String>,
    headers: HeaderMap,
    Json(payload): Json<VesselDockPayload>,
) -> Result<(StatusCode, Json<IngestAck>), HttpError> {
    let api_key = headers.get("x-api-key").and_then(|v| v.to_str().ok());
    if !state.verify_api_key(api_key) {
        return Err(HttpError::new(
            StatusCode::UNAUTHORIZED,
            "INVALID_SIGNATURE",
            "invalid or missing x-api-key",
        ));
    }

    let lh = state
        .store
        .lock()
        .await
        .get_lighthouse(&lighthouse_id)
        .map_err(|e| HttpError::new(StatusCode::INTERNAL_SERVER_ERROR, "DB_ERROR", e.to_string()))?
        .ok_or_else(|| HttpError::new(StatusCode::NOT_FOUND, "LIGHTHOUSE_NOT_FOUND", "unknown lighthouse_id"))?;

    let docked_at_ms = payload.docked_at_ms.unwrap_or_else(now_ms);
    let fragment = compute_maritime_drop_fragment(
        &lh.lighthouse_id,
        &lh.port_unlocode,
        payload.drop_kind,
        &payload.vessel_ref,
        &payload.payload_digest_hex,
        docked_at_ms,
    );

    let event = LighthouseDropEvent {
        arrival_id: Uuid::new_v4().to_string(),
        lighthouse_id: lh.lighthouse_id,
        port_unlocode: lh.port_unlocode,
        lat: lh.lat,
        lon: lh.lon,
        vessel_ref: payload.vessel_ref,
        drop_kind: payload.drop_kind,
        customs_ref_hash: payload.customs_ref_hash,
        payload_digest_hex: payload.payload_digest_hex,
        fragment: fragment.clone(),
        docked_at_ms,
    };

    let _ = state.ingest_tx.try_send(IngestMessage::Maritime(event));
    Ok((
        StatusCode::ACCEPTED,
        Json(IngestAck {
            accepted: true,
            extracted_fragment: fragment,
        }),
    ))
}

#[utoipa::path(get, path = "/v1/lighthouses/{lighthouse_id}/arrivals", responses((status = 200, body = Vec<LighthouseDropEvent>)))]
pub async fn list_lighthouse_arrivals(
    State(state): State<Arc<AppState>>,
    Path(lighthouse_id): Path<String>,
) -> Result<Json<Vec<LighthouseDropEvent>>, HttpError> {
    let list = state
        .store
        .lock()
        .await
        .list_lighthouse_arrivals(&lighthouse_id, 50)
        .map_err(|e| HttpError::new(StatusCode::INTERNAL_SERVER_ERROR, "DB_ERROR", e.to_string()))?;
    Ok(Json(list))
}
```

Create `crates/digitalterrakey-server/src/routes/threats.rs`:
```rust
use crate::routes::HttpError;
use crate::state::AppState;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use digitalterrakey_crypto::compute_kraken_alert_fragment;
use digitalterrakey_domain::{
    AlertSeverity, HoneypotEventInput, KrakenAlert, KrakenKind, SimulateKrakenInput,
    SpatialPointZoom,
};
use digitalterrakey_ingestors::IngestMessage;
use serde::Deserialize;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

#[derive(Deserialize)]
pub struct ThreatAlertsQuery {
    pub severity: Option<AlertSeverity>,
    #[serde(default = "default_true")]
    pub include_simulations: bool,
}

fn default_true() -> bool {
    true
}

#[utoipa::path(post, path = "/v1/threat/honeypot", request_body = HoneypotEventInput, responses((status = 202, body = KrakenAlert)))]
pub async fn ingest_honeypot(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(input): Json<HoneypotEventInput>,
) -> Result<(StatusCode, Json<KrakenAlert>), HttpError> {
    let api_key = headers.get("x-api-key").and_then(|v| v.to_str().ok());
    if !state.verify_api_key(api_key) {
        return Err(HttpError::new(StatusCode::UNAUTHORIZED, "INVALID_SIGNATURE", "invalid or missing x-api-key"));
    }
    let _ = SpatialPointZoom::new(input.lat, input.lon, 10.0)
        .map_err(|e| HttpError::new(StatusCode::BAD_REQUEST, "INVALID_COORDINATES", e.to_string()))?;

    let alert_id = format!("hp-{}", Uuid::new_v4());
    let detected_at_ms = now_ms();
    let fragment = compute_kraken_alert_fragment(
        &alert_id,
        KrakenKind::HoneypotTrip,
        &input.region_name,
        &input.payload_digest_hex,
        detected_at_ms,
    );
    let summary = format!(
        "Honeypot {} triggered ({}) asn={}",
        input.sensor_id,
        input.attack_vector,
        input.source_asn.as_deref().unwrap_or("unknown")
    );
    let alert = KrakenAlert {
        alert_id,
        kind: KrakenKind::HoneypotTrip,
        severity: input.severity,
        is_simulation: false,
        region_name: input.region_name,
        lat: input.lat,
        lon: input.lon,
        radius_km: 150.0,
        summary,
        fragment,
        detected_at_ms,
    };
    state
        .store
        .lock()
        .await
        .record_kraken_alert(&alert)
        .map_err(|e| HttpError::new(StatusCode::INTERNAL_SERVER_ERROR, "DB_ERROR", e.to_string()))?;
    let _ = state.ingest_tx.try_send(IngestMessage::Kraken(alert.clone()));
    Ok((StatusCode::ACCEPTED, Json(alert)))
}

#[utoipa::path(post, path = "/v1/threat/kraken/simulate", request_body = SimulateKrakenInput, responses((status = 202, body = KrakenAlert)))]
pub async fn simulate_kraken(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(input): Json<SimulateKrakenInput>,
) -> Result<(StatusCode, Json<KrakenAlert>), HttpError> {
    let api_key = headers.get("x-api-key").and_then(|v| v.to_str().ok());
    if !state.verify_api_key(api_key) {
        return Err(HttpError::new(StatusCode::UNAUTHORIZED, "INVALID_SIGNATURE", "invalid or missing x-api-key"));
    }
    let _ = SpatialPointZoom::new(input.lat, input.lon, 5.0)
        .map_err(|e| HttpError::new(StatusCode::BAD_REQUEST, "INVALID_COORDINATES", e.to_string()))?;

    let alert_id = format!("sim-kraken-{}", Uuid::new_v4());
    let detected_at_ms = now_ms();
    let fragment = compute_kraken_alert_fragment(
        &alert_id,
        KrakenKind::SimulatedKraken,
        &input.region_name,
        &input.summary,
        detected_at_ms,
    );
    let alert = KrakenAlert {
        alert_id,
        kind: KrakenKind::SimulatedKraken,
        severity: input.severity,
        is_simulation: true,
        region_name: input.region_name,
        lat: input.lat,
        lon: input.lon,
        radius_km: input.radius_km.clamp(10.0, 10_000.0),
        summary: input.summary,
        fragment,
        detected_at_ms,
    };
    state
        .store
        .lock()
        .await
        .record_kraken_alert(&alert)
        .map_err(|e| HttpError::new(StatusCode::INTERNAL_SERVER_ERROR, "DB_ERROR", e.to_string()))?;
    let _ = state.ingest_tx.try_send(IngestMessage::Kraken(alert.clone()));
    Ok((StatusCode::ACCEPTED, Json(alert)))
}

#[utoipa::path(get, path = "/v1/threat/alerts", responses((status = 200, body = Vec<KrakenAlert>)))]
pub async fn list_threat_alerts(
    State(state): State<Arc<AppState>>,
    Query(q): Query<ThreatAlertsQuery>,
) -> Result<Json<Vec<KrakenAlert>>, HttpError> {
    let alerts = state
        .store
        .lock()
        .await
        .list_kraken_alerts(q.severity, q.include_simulations)
        .map_err(|e| HttpError::new(StatusCode::INTERNAL_SERVER_ERROR, "DB_ERROR", e.to_string()))?;
    Ok(Json(alerts))
}
```

Create `crates/digitalterrakey-server/src/routes/insights.rs`:
```rust
use crate::routes::HttpError;
use crate::state::{sha256_hex, AppState};
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use digitalterrakey_domain::{HeatmapCell, IssuedApiKeyResponse, PingCurrent, PresenceState, TopPlaceInsight};
use rand_core::{OsRng, RngCore};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use utoipa::ToSchema;
use uuid::Uuid;

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

#[derive(Deserialize)]
pub struct TopPlacesQuery {
    pub lat: f64,
    pub lon: f64,
    #[serde(default = "default_radius_km")]
    pub radius_km: f64,
    #[serde(default = "default_limit")]
    pub limit: usize,
}

fn default_radius_km() -> f64 { 25.0 }
fn default_limit() -> usize { 5 }

#[derive(Deserialize)]
pub struct HeatmapQuery {
    #[serde(default = "default_zoom")]
    pub zoom: f64,
}
fn default_zoom() -> f64 { 12.0 }

#[derive(Deserialize, ToSchema)]
pub struct IssueApiKeyInput {
    pub client_name: String,
    pub scopes: Vec<String>,
}

async fn check_scoped_key(state: &Arc<AppState>, headers: &HeaderMap, required_scope: &str) -> bool {
    let key = headers.get("x-api-key").and_then(|v| v.to_str().ok());
    if state.verify_api_key(key) {
        return true;
    }
    let Some(k) = key else { return false };
    let hashed = sha256_hex(k);
    if let Ok(Some(scopes)) = state.store.lock().await.find_api_key_scopes(&hashed) {
        return scopes.iter().any(|s| s == required_scope || s == "*");
    }
    false
}

#[utoipa::path(get, path = "/v1/ping/currents", responses((status = 200, body = Vec<PingCurrent>)))]
pub async fn list_ping_currents(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<PingCurrent>>, HttpError> {
    let list = state
        .store
        .lock()
        .await
        .list_ping_currents()
        .map_err(|e| HttpError::new(StatusCode::INTERNAL_SERVER_ERROR, "DB_ERROR", e.to_string()))?;
    Ok(Json(list))
}

#[utoipa::path(get, path = "/v1/insights/heatmap", responses((status = 200, body = Vec<HeatmapCell>)))]
pub async fn get_heatmap(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<HeatmapQuery>,
) -> Result<Json<Vec<HeatmapCell>>, HttpError> {
    if !check_scoped_key(&state, &headers, "heatmap_insights").await {
        return Err(HttpError::new(StatusCode::UNAUTHORIZED, "INVALID_SIGNATURE", "missing heatmap_insights API key"));
    }
    let reefs = state
        .store
        .lock()
        .await
        .list_reefs(None, None, None)
        .map_err(|e| HttpError::new(StatusCode::INTERNAL_SERVER_ERROR, "DB_ERROR", e.to_string()))?;

    let mut buckets: HashMap<u64, (f64, f64, u64)> = HashMap::new();
    for r in reefs {
        let qk = digitalterrakey_wave::encode_quadkey(r.lat, r.lon, q.zoom.clamp(1.0, 20.0));
        let entry = buckets.entry(qk).or_insert((r.lat, r.lon, 0));
        entry.2 += 1;
    }
    let max_hits = buckets.values().map(|v| v.2).max().unwrap_or(1) as f64;
    let mut cells: Vec<HeatmapCell> = buckets
        .into_iter()
        .map(|(quadkey, (lat, lon, active_signals))| HeatmapCell {
            quadkey,
            lat,
            lon,
            active_signals,
            intensity: (active_signals as f64 / max_hits).clamp(0.0, 1.0),
        })
        .collect();
    cells.sort_by(|a, b| b.active_signals.cmp(&a.active_signals));
    Ok(Json(cells))
}

#[utoipa::path(get, path = "/v1/insights/top-places", responses((status = 200, body = Vec<TopPlaceInsight>)))]
pub async fn get_top_places(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<TopPlacesQuery>,
) -> Result<Json<Vec<TopPlaceInsight>>, HttpError> {
    if !check_scoped_key(&state, &headers, "heatmap_insights").await {
        return Err(HttpError::new(StatusCode::UNAUTHORIZED, "INVALID_SIGNATURE", "missing heatmap_insights API key"));
    }
    let reefs = state
        .store
        .lock()
        .await
        .list_reefs(None, None, None)
        .map_err(|e| HttpError::new(StatusCode::INTERNAL_SERVER_ERROR, "DB_ERROR", e.to_string()))?;

    let mut ranked: Vec<TopPlaceInsight> = reefs
        .into_iter()
        .filter_map(|r| {
            let d = digitalterrakey_wave::haversine_km(q.lat, q.lon, r.lat, r.lon);
            if d <= q.radius_km.clamp(0.5, 500.0) {
                Some(TopPlaceInsight {
                    place_id: r.reef_id,
                    name: r.name,
                    lat: r.lat,
                    lon: r.lon,
                    distance_km: d,
                    probe_hits: 1 + r.opportunity_signals.len() as u64,
                    presence_state: r.presence_state,
                    niche_alert: r.presence_state == PresenceState::PhysicalOnly,
                })
            } else {
                None
            }
        })
        .collect();
    ranked.sort_by(|a, b| b.probe_hits.cmp(&a.probe_hits).then_with(|| a.distance_km.total_cmp(&b.distance_km)));
    ranked.truncate(q.limit.clamp(1, 50));
    Ok(Json(ranked))
}

#[utoipa::path(post, path = "/v1/data/api-keys", request_body = IssueApiKeyInput, responses((status = 201, body = IssuedApiKeyResponse)))]
pub async fn issue_data_api_key(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(input): Json<IssueApiKeyInput>,
) -> Result<(StatusCode, Json<IssuedApiKeyResponse>), HttpError> {
    let admin = headers.get("x-api-key").and_then(|v| v.to_str().ok());
    if !state.verify_api_key(admin) {
        return Err(HttpError::new(StatusCode::UNAUTHORIZED, "INVALID_SIGNATURE", "admin x-api-key required"));
    }
    let mut raw = [0u8; 24];
    OsRng.fill_bytes(&mut raw);
    let api_key_once = format!("dtk_live_{}", hex::encode(raw));
    let key_sha = sha256_hex(&api_key_once);
    let key_id = Uuid::new_v4().to_string();
    let created = now_ms();
    state
        .store
        .lock()
        .await
        .insert_api_key_hash(&key_id, &input.client_name, &key_sha, &input.scopes, created)
        .map_err(|e| HttpError::new(StatusCode::INTERNAL_SERVER_ERROR, "DB_ERROR", e.to_string()))?;
    Ok((
        StatusCode::CREATED,
        Json(IssuedApiKeyResponse {
            key_id,
            client_name: input.client_name,
            scopes: input.scopes,
            api_key_once,
            created_at_ms: created,
        }),
    ))
}
```

Create `crates/digitalterrakey-server/src/routes/stream.rs`:
```rust
use crate::state::AppState;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::response::IntoResponse;
use std::sync::Arc;

pub async fn ws_stream(ws: WebSocketUpgrade, State(state): State<Arc<AppState>>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(mut socket: WebSocket, state: Arc<AppState>) {
    let mut rx = state.stream_tx.subscribe();
    while let Ok(msg) = rx.recv().await {
        let Ok(payload) = serde_json::to_string(&msg) else { continue };
        if socket.send(Message::Text(payload.into())).await.is_err() {
            break;
        }
    }
}
```

Create `crates/digitalterrakey-server/src/routes/keys.rs`:
```rust
use crate::routes::HttpError;
use crate::state::AppState;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use digitalterrakey_crypto::{derive_key_material, KeyDerivationRequest};
use digitalterrakey_domain::{DerivedKeyEnvelope, EntropyHealth, KeyFormat, SpatialPointZoom};
use rand_core::OsRng;
use serde::Deserialize;
use std::sync::Arc;
use utoipa::ToSchema;

#[derive(Deserialize, ToSchema)]
pub struct DeriveKeyInput {
    pub lat: f64,
    pub lon: f64,
    pub zoom: f64,
    pub format: KeyFormat,
    #[serde(default)]
    pub derivation_path: Option<String>,
    #[serde(default)]
    pub client_commitment_hex: Option<String>,
    #[serde(default)]
    pub require_healthy: bool,
}

#[utoipa::path(post, path = "/v1/keys/derive", request_body = DeriveKeyInput, responses((status = 200, body = DerivedKeyEnvelope)))]
pub async fn derive_key(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(input): Json<DeriveKeyInput>,
) -> Result<Json<DerivedKeyEnvelope>, HttpError> {
    let api_key = headers.get("x-api-key").and_then(|v| v.to_str().ok());
    if !state.verify_api_key(api_key) {
        return Err(HttpError::new(StatusCode::UNAUTHORIZED, "INVALID_SIGNATURE", "invalid or missing x-api-key"));
    }

    let point = SpatialPointZoom::new(input.lat, input.lon, input.zoom)
        .map_err(|e| HttpError::new(StatusCode::BAD_REQUEST, "INVALID_COORDINATES", e.to_string()))?;

    let client_entropy = match input.client_commitment_hex {
        Some(ref hex_str) => {
            let bytes = hex::decode(hex_str)
                .map_err(|_| HttpError::new(StatusCode::BAD_REQUEST, "INVALID_COMMITMENT", "expected 64 hex chars"))?;
            let arr: [u8; 32] = bytes
                .try_into()
                .map_err(|_| HttpError::new(StatusCode::BAD_REQUEST, "INVALID_COMMITMENT", "expected 32 bytes"))?;
            Some(arr)
        }
        None => None,
    };

    let (health, quadkey, wave_vec) = {
        let wave = state.wave.lock().await;
        let h = wave.current_health();
        if h == EntropyHealth::Halted || (input.require_healthy && h != EntropyHealth::Healthy) {
            return Err(HttpError::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "ENTROPY_HALTED",
                "entropy source health insufficient for private key derivation",
            ));
        }
        let (qk, wf) = wave.sample_field(point);
        (h, qk, wf)
    };

    let pulse_hash = *state.last_pulse_hash.lock().await;
    let tick = *state.last_tick.lock().await;

    let env = derive_key_material(
        KeyDerivationRequest {
            security_tier: point.security_tier(),
            format: input.format,
            tick_unix_sec: tick,
            pulse_hash,
            quadkey,
            wave_field_vector: wave_vec,
            interactive_picks: &[],
            client_entropy,
            derivation_path: input.derivation_path.as_deref(),
            health_status: health,
        },
        &mut OsRng,
    )
    .map_err(|e| HttpError::new(StatusCode::BAD_REQUEST, "DERIVATION_ERROR", e.to_string()))?;

    Ok(Json(env))
}
```

Create `crates/digitalterrakey-server/src/routes/forge.rs`:
```rust
use crate::routes::HttpError;
use crate::state::{AppState, ForgeSession};
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use digitalterrakey_crypto::{derive_key_material, extract_two_char_from_digest, KeyDerivationRequest};
use digitalterrakey_domain::{
    DerivedKeyEnvelope, EntropyHealth, KeyFormat, SecurityTier, SpatialPointZoom, TwoCharFragment,
};
use rand_core::{OsRng, RngCore};
use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use subtle::ConstantTimeEq;
use utoipa::ToSchema;
use uuid::Uuid;

fn now_sec() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[derive(Serialize, ToSchema)]
pub struct CreateForgeSessionResponse {
    pub session_id: String,
    pub session_token: String,
    pub expires_at_sec: i64,
}

#[derive(Deserialize, ToSchema)]
pub struct ForgePickInput {
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub zoom: Option<f64>,
    pub buoy_id: Option<String>,
    pub client_commitment_hex: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct ForgePickResponse {
    pub captured_fragment: TwoCharFragment,
    pub total_picks: usize,
    pub max_security_tier: SecurityTier,
}

#[derive(Deserialize, ToSchema)]
pub struct FinalizeForgeInput {
    pub format: KeyFormat,
    #[serde(default)]
    pub derivation_path: Option<String>,
}

#[utoipa::path(post, path = "/v1/forge/session", responses((status = 201, body = CreateForgeSessionResponse)))]
pub async fn create_session(
    State(state): State<Arc<AppState>>,
) -> (StatusCode, Json<CreateForgeSessionResponse>) {
    let session_id = Uuid::new_v4().to_string();
    let mut tok_bytes = [0u8; 24];
    OsRng.fill_bytes(&mut tok_bytes);
    let session_token = hex::encode(tok_bytes);
    let expires_at_sec = now_sec() + 120;

    state.forge_sessions.lock().await.insert(
        session_id.clone(),
        ForgeSession {
            session_token: session_token.clone(),
            expires_at_sec,
            picks: Vec::new(),
            max_tier: SecurityTier::T1Orbit,
            last_point: None,
            client_commitments: Vec::new(),
        },
    );

    (
        StatusCode::CREATED,
        Json(CreateForgeSessionResponse {
            session_id,
            session_token,
            expires_at_sec,
        }),
    )
}

#[utoipa::path(post, path = "/v1/forge/{id}/pick", request_body = ForgePickInput, responses((status = 200, body = ForgePickResponse)))]
pub async fn pick_digit(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(input): Json<ForgePickInput>,
) -> Result<Json<ForgePickResponse>, HttpError> {
    let token = headers
        .get("x-forge-token")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| HttpError::new(StatusCode::UNAUTHORIZED, "INVALID_SIGNATURE", "missing x-forge-token"))?;

    let point = if let (Some(lat), Some(lon), Some(zoom)) = (input.lat, input.lon, input.zoom) {
        Some(
            SpatialPointZoom::new(lat, lon, zoom)
                .map_err(|e| HttpError::new(StatusCode::BAD_REQUEST, "INVALID_COORDINATES", e.to_string()))?,
        )
    } else {
        None
    };

    let commitment: Option<[u8; 32]> = match input.client_commitment_hex {
        Some(ref h) => {
            let b = hex::decode(h)
                .map_err(|_| HttpError::new(StatusCode::BAD_REQUEST, "INVALID_COMMITMENT", "invalid hex"))?;
            Some(
                b.try_into()
                    .map_err(|_| HttpError::new(StatusCode::BAD_REQUEST, "INVALID_COMMITMENT", "expected 32 bytes"))?,
            )
        }
        None => None,
    };

    let captured = {
        let wave = state.wave.lock().await;
        if let Some(ref buoy_id) = input.buoy_id {
            wave.buoy_fragment(buoy_id)
                .ok_or_else(|| HttpError::new(StatusCode::NOT_FOUND, "BUOY_NOT_FOUND", "unknown buoy_id"))?
        } else if let Some(pt) = point {
            let (_, wf) = wave.sample_field(pt);
            let digest: [u8; 32] = Sha3_256::digest(wf).into();
            extract_two_char_from_digest(&digest)
        } else {
            return Err(HttpError::new(
                StatusCode::BAD_REQUEST,
                "INVALID_COORDINATES",
                "provide either (lat, lon, zoom) or buoy_id",
            ));
        }
    };

    let mut sessions = state.forge_sessions.lock().await;
    let sess = sessions
        .get_mut(&id)
        .ok_or_else(|| HttpError::new(StatusCode::NOT_FOUND, "SESSION_NOT_FOUND", "forge session not found"))?;
    if !bool::from(sess.session_token.as_bytes().ct_eq(token.as_bytes())) {
        return Err(HttpError::new(StatusCode::UNAUTHORIZED, "INVALID_SIGNATURE", "invalid forge token"));
    }

    sess.picks.push(captured.clone());
    if let Some(pt) = point {
        let tier = pt.security_tier();
        if tier > sess.max_tier {
            sess.max_tier = tier;
        }
        sess.last_point = Some(pt);
    }
    if let Some(c) = commitment {
        sess.client_commitments.push(c);
    }

    Ok(Json(ForgePickResponse {
        captured_fragment: captured,
        total_picks: sess.picks.len(),
        max_security_tier: sess.max_tier,
    }))
}

#[utoipa::path(post, path = "/v1/forge/{id}/finalize", request_body = FinalizeForgeInput, responses((status = 200, body = DerivedKeyEnvelope)))]
pub async fn finalize_session(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(input): Json<FinalizeForgeInput>,
) -> Result<Json<DerivedKeyEnvelope>, HttpError> {
    let token = headers
        .get("x-forge-token")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| HttpError::new(StatusCode::UNAUTHORIZED, "INVALID_SIGNATURE", "missing x-forge-token"))?;

    let sess = {
        let mut sessions = state.forge_sessions.lock().await;
        let valid = sessions
            .get(&id)
            .map(|s| bool::from(s.session_token.as_bytes().ct_eq(token.as_bytes())))
            .unwrap_or(false);
        if !valid {
            return Err(HttpError::new(StatusCode::UNAUTHORIZED, "INVALID_SIGNATURE", "invalid session or token"));
        }
        sessions.remove(&id).expect("verified session exists")
    };

    let point = sess
        .last_point
        .unwrap_or_else(|| SpatialPointZoom::new(0.0, 0.0, 10.0).expect("valid default"));

    let (health, quadkey, wave_vec) = {
        let wave = state.wave.lock().await;
        let h = wave.current_health();
        if h == EntropyHealth::Halted {
            return Err(HttpError::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "ENTROPY_HALTED",
                "entropy source health halted",
            ));
        }
        let (qk, wf) = wave.sample_field(point);
        (h, qk, wf)
    };

    let client_entropy = if sess.client_commitments.is_empty() {
        None
    } else {
        let mut h = blake3::Hasher::new();
        for c in &sess.client_commitments {
            h.update(c);
        }
        Some(*h.finalize().as_bytes())
    };

    let pulse_hash = *state.last_pulse_hash.lock().await;
    let tick = *state.last_tick.lock().await;

    let env = derive_key_material(
        KeyDerivationRequest {
            security_tier: sess.max_tier,
            format: input.format,
            tick_unix_sec: tick,
            pulse_hash,
            quadkey,
            wave_field_vector: wave_vec,
            interactive_picks: &sess.picks,
            client_entropy,
            derivation_path: input.derivation_path.as_deref(),
            health_status: health,
        },
        &mut OsRng,
    )
    .map_err(|e| HttpError::new(StatusCode::BAD_REQUEST, "DERIVATION_ERROR", e.to_string()))?;

    // `sess` drops here and triggers ZeroizeOnDrop automatically
    Ok(Json(env))
}
```

Create `crates/digitalterrakey-server/src/routes/ingest.rs`:
```rust
use crate::routes::HttpError;
use crate::state::{sha256_hex, AppState};
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use digitalterrakey_crypto::compute_tide_event_fragment;
use digitalterrakey_domain::{GeographicAccountEvent, TideEvent, TideSourceKind, TwoCharFragment};
use digitalterrakey_ingestors::{FaceCheckRejectReason, IngestMessage};
use serde::Serialize;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use utoipa::ToSchema;

fn now_sec() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn now_ns() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0)
}

#[derive(Serialize, ToSchema)]
pub struct IngestAck {
    pub accepted: bool,
    pub extracted_fragment: TwoCharFragment,
}

#[utoipa::path(post, path = "/v1/accounts/events", request_body = GeographicAccountEvent, responses((status = 202, body = IngestAck)))]
pub async fn ingest_account_event(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(input): Json<GeographicAccountEvent>,
) -> Result<(StatusCode, Json<IngestAck>), HttpError> {
    let key = headers
        .get("x-account-key")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| HttpError::new(StatusCode::UNAUTHORIZED, "INVALID_SIGNATURE", "missing x-account-key"))?;
    let key_hash = sha256_hex(key);
    let account = state
        .store
        .lock()
        .await
        .find_geographic_account_by_key_hash(&key_hash)
        .map_err(|e| HttpError::new(StatusCode::INTERNAL_SERVER_ERROR, "DB_ERROR", e.to_string()))?
        .ok_or_else(|| HttpError::new(StatusCode::UNAUTHORIZED, "INVALID_SIGNATURE", "unknown geographic account"))?;

    let ts = now_ns();
    let combined = format!("{}|{}", input.media_url_or_title, input.payload_digest_hex);
    let fragment = compute_tide_event_fragment(&account.0, combined.as_bytes(), ts);
    let _ = state.ingest_tx.try_send(IngestMessage::Tide(TideEvent {
        source_kind: TideSourceKind::GeographicAccount,
        source_id: account.0,
        lat: Some(account.1),
        lon: Some(account.2),
        fetched_at_ns: ts,
        fragment: fragment.clone(),
    }));

    Ok((
        StatusCode::ACCEPTED,
        Json(IngestAck {
            accepted: true,
            extracted_fragment: fragment,
        }),
    ))
}

#[utoipa::path(post, path = "/v1/ingest/facecheck/pulse", responses((status = 202, body = IngestAck)))]
pub async fn ingest_facecheck_pulse(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    raw_body: Bytes,
) -> Result<(StatusCode, Json<IngestAck>), HttpError> {
    let key_id = headers
        .get("x-facecheck-key-id")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| HttpError::new(StatusCode::UNAUTHORIZED, "INVALID_SIGNATURE", "missing x-facecheck-key-id"))?;
    let ts_str = headers
        .get("x-facecheck-timestamp")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| HttpError::new(StatusCode::UNAUTHORIZED, "INVALID_SIGNATURE", "missing x-facecheck-timestamp"))?;
    let ts: i64 = ts_str
        .parse()
        .map_err(|_| HttpError::new(StatusCode::UNAUTHORIZED, "INVALID_SIGNATURE", "invalid timestamp"))?;
    let sig = headers
        .get("x-facecheck-signature")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| HttpError::new(StatusCode::UNAUTHORIZED, "INVALID_SIGNATURE", "missing x-facecheck-signature"))?;

    let bio = state
        .facecheck
        .lock()
        .await
        .verify_and_extract(key_id, ts, sig, &raw_body, now_sec())
        .map_err(|reason| match reason {
            FaceCheckRejectReason::InvalidSignature => {
                HttpError::new(StatusCode::UNAUTHORIZED, "INVALID_SIGNATURE", "invalid FaceCheck HMAC")
            }
            FaceCheckRejectReason::ReplayDetected => {
                HttpError::new(StatusCode::CONFLICT, "REPLAY_DETECTED", "timestamp expired or duplicate event")
            }
            FaceCheckRejectReason::PrivacyViolation => HttpError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "PRIVACY_POLICY_VIOLATION",
                "FaceCheck payload must contain only pseudonymized 64-hex fish_id and allowed fields",
            ),
        })?;

    let frag = bio.fragment.clone();
    let _ = state.ingest_tx.try_send(IngestMessage::Bio(bio));
    Ok((
        StatusCode::ACCEPTED,
        Json(IngestAck {
            accepted: true,
            extracted_fragment: frag,
        }),
    ))
}
```

Update `crates/digitalterrakey-server/src/lib.rs`:
```rust
pub mod routes;
pub mod state;
pub mod storage;
pub mod ticker;

pub use routes::build_router;
```

Add `blake3.workspace = true` and `sha3.workspace = true` to `[dependencies]` of `crates/digitalterrakey-server/Cargo.toml`.

Create `crates/digitalterrakey-server/src/main.rs`:
```rust
use digitalterrakey_ingestors::spawn_live_ingestors;
use digitalterrakey_server::build_router;
use digitalterrakey_server::state::{AppConfig, AppState};
use digitalterrakey_server::ticker::spawn_tick_loop;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .json()
        .init();

    let cfg = AppConfig::from_env();
    let bind_addr = cfg.bind_addr.clone();
    let enable_live = cfg.enable_live_ingestors;
    let state = AppState::new(cfg).expect("initialize DigitalTerraKey Core state");

    let rx = state.ingest_rx.lock().await.take().expect("ingest receiver");
    let _tick_handle = spawn_tick_loop(state.clone(), rx);
    if enable_live {
        let _ingestors = spawn_live_ingestors(state.ingest_tx.clone());
    }

    let app = build_router(state);
    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .expect("bind TCP listener");
    tracing::info!(bind_addr = %bind_addr, "DigitalTerraKey Core listening");
    axum::serve(listener, app).await.expect("serve HTTP");
}
```

- [ ] **Step 4: Run integration tests**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-server`
Expected: All unit + end-to-end REST/Ed25519/Merkle/Forge/FaceCheck/Fail-Closed tests PASS.

- [ ] **Step 5: Commit Task 8**

```bash
git add -- crates/digitalterrakey-server/Cargo.toml crates/digitalterrakey-server/src/lib.rs crates/digitalterrakey-server/src/main.rs crates/digitalterrakey-server/src/routes/mod.rs crates/digitalterrakey-server/src/routes/public.rs crates/digitalterrakey-server/src/routes/lighthouses.rs crates/digitalterrakey-server/src/routes/threats.rs crates/digitalterrakey-server/src/routes/insights.rs crates/digitalterrakey-server/src/routes/stream.rs crates/digitalterrakey-server/src/routes/forge.rs crates/digitalterrakey-server/src/routes/keys.rs crates/digitalterrakey-server/src/routes/ingest.rs crates/digitalterrakey-server/tests/api_integration.rs
git commit -m "feat(server): add Axum REST/OpenAPI 3.1 routes, lighthouses, fish snapshots, WS 1Hz stream, and key derivation"
```

---

### Task 9: Zero-Retention Security Audit, Open-Source GitHub Governance Files & Full Workspace + WASM Verification Gate

**Files:**
- Create: `crates/digitalterrakey-server/tests/zero_retention_audit.rs`
- Create: `LICENSE` (Apache-2.0)
- Create: `README.md`
- Create: `CONTRIBUTING.md`
- Create: `SECURITY.md`
- Create: `.github/CODEOWNERS`
- Create: `.github/workflows/ci.yml`

**Interfaces:**
- Consumes: `digitalterrakey_server::{build_router, state::{AppConfig, AppState}, ticker::run_single_tick}`, `digitalterrakey_domain::*`
- Produces: Automated zero-retention proof verifying SQLite contains zero private secrets, mnemonics, client commitments, or user `(lat, lon, zoom)` coordinates across all 4 `SecurityTier`s (`T1_ORBIT` .. `T4_FACE_TO_FACE`), plus a live TCP WebSocket `WS /v1/stream` 1 Hz broadcast verification test.

- [ ] **Step 1: Write `crates/digitalterrakey-server/tests/zero_retention_audit.rs`**

Create `crates/digitalterrakey-server/tests/zero_retention_audit.rs`:
```rust
use axum::body::Body;
use axum::http::{Request, StatusCode};
use digitalterrakey_domain::DerivedKeyEnvelope;
use digitalterrakey_server::build_router;
use digitalterrakey_server::state::{AppConfig, AppState};
use digitalterrakey_server::ticker::run_single_tick;
use serde_json::Value;
use tower::ServiceExt;

#[tokio::test]
async fn sqlite_never_retains_private_keys_commitments_or_user_coordinates() {
    let state = AppState::new(AppConfig::in_memory_for_test()).unwrap();
    let _ = run_single_tick(&state, 1_700_000_100).await;
    let app = build_router(state.clone());

    let sentinel_commitment = "deadbeefcafe0123456789abcdef0123456789abcdef0123456789abcdef9999";
    let sentinel_lat = 17.1234567_f64;
    let sentinel_lon = -96.7654321_f64;

    let mut emitted_secrets: Vec<String> = Vec::new();
    for (zoom, fmt) in [
        (3.5, "raw_seed"),
        (10.5, "bip39"),
        (16.5, "ed25519"),
        (27.5, "raw_seed"),
    ] {
        let payload = serde_json::json!({
            "lat": sentinel_lat,
            "lon": sentinel_lon,
            "zoom": zoom,
            "format": fmt,
            "client_commitment_hex": sentinel_commitment
        });
        let resp = app
            .clone()
            .oneshot(
                Request::post("/v1/keys/derive")
                    .header("content-type", "application/json")
                    .header("x-api-key", "test-api-key")
                    .body(Body::from(payload.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(resp.into_body(), 1024 * 1024).await.unwrap();
        let env: DerivedKeyEnvelope = serde_json::from_slice(&bytes).unwrap();
        emitted_secrets.push(env.secret_material);
    }

    // Also run an interactive forge session with sentinel coordinates and verify cleanup
    let sess_resp = app
        .clone()
        .oneshot(Request::post("/v1/forge/session").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let sess_bytes = axum::body::to_bytes(sess_resp.into_body(), 65536).await.unwrap();
    let sess_json: Value = serde_json::from_slice(&sess_bytes).unwrap();
    let sid = sess_json["session_id"].as_str().unwrap();
    let token = sess_json["session_token"].as_str().unwrap();

    let _ = app
        .clone()
        .oneshot(
            Request::post(format!("/v1/forge/{sid}/pick"))
                .header("content-type", "application/json")
                .header("x-forge-token", token)
                .body(Body::from(
                    serde_json::json!({
                        "lat": sentinel_lat,
                        "lon": sentinel_lon,
                        "zoom": 24.5,
                        "client_commitment_hex": sentinel_commitment
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    let fin_resp = app
        .clone()
        .oneshot(
            Request::post(format!("/v1/forge/{sid}/finalize"))
                .header("content-type", "application/json")
                .header("x-forge-token", token)
                .body(Body::from(r#"{"format":"raw_seed"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    let fin_bytes = axum::body::to_bytes(fin_resp.into_body(), 65536).await.unwrap();
    let fin_env: DerivedKeyEnvelope = serde_json::from_slice(&fin_bytes).unwrap();
    emitted_secrets.push(fin_env.secret_material);

    // Ensure finalized forge session was evicted from memory
    assert!(state.forge_sessions.lock().await.is_empty());

    // Dump all 14 SQLite tables and assert ZERO occurrences of any secret, commitment, or coordinate
    let db_dump = state.store.lock().await.dump_all_table_text_for_audit().unwrap();
    assert!(!db_dump.contains(sentinel_commitment), "client commitment leaked into SQLite");
    assert!(!db_dump.contains("17.1234567"), "private lat leaked into SQLite");
    assert!(!db_dump.contains("-96.7654321"), "private lon leaked into SQLite");
    for secret in &emitted_secrets {
        assert!(!db_dump.contains(secret), "private secret material leaked into SQLite");
    }
}
```

- [ ] **Step 2: Create Open-Source GitHub repository & sole-owner governance files (`LICENSE`, `README.md`, `CONTRIBUTING.md`, `SECURITY.md`, `.github/CODEOWNERS`, `.github/workflows/ci.yml`)**

Create `LICENSE` (full standard Apache License 2.0 text), `README.md` (project overview, `ARCHITECT:v1.0.0` architecture, quickstart `cargo run -p digitalterrakey-server`, OpenAPI/WS endpoints, WASM build instructions, zero-retention privacy guarantees), `CONTRIBUTING.md` (PR workflow noting sole-maintainer merge approval via CODEOWNERS), `SECURITY.md` (responsible cryptographic disclosure), `.github/CODEOWNERS` (`* @<github-owner>` — resolved from the authenticated GitHub owner handle at publish time), and `.github/workflows/ci.yml`:
```yaml
name: DigitalTerraKey CI

on:
  push:
    branches: [main]
  pull_request:
    branches: [main]

jobs:
  verify:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          targets: wasm32-unknown-unknown
          components: clippy
      - run: cargo test --workspace --release
      - run: cargo clippy --workspace --all-targets -- -D warnings
      - run: cargo check --target wasm32-unknown-unknown -p digitalterrakey-domain --no-default-features
      - run: cargo check --target wasm32-unknown-unknown -p digitalterrakey-crypto
      - run: cargo check --target wasm32-unknown-unknown -p digitalterrakey-wave
```

- [ ] **Step 3: Run full workspace verification gate (tests, clippy, WASM cross-compile, release build)**

Run:
```bash
export PATH="$HOME/.cargo/bin:$PATH"
cargo test --workspace --release
cargo clippy --workspace --all-targets -- -D warnings
cargo check --target wasm32-unknown-unknown -p digitalterrakey-domain --no-default-features
cargo check --target wasm32-unknown-unknown -p digitalterrakey-crypto
cargo check --target wasm32-unknown-unknown -p digitalterrakey-wave
```
Expected:
- All workspace tests PASS (unit, SLIP-0010, BIP-32, 10,000-sample statistical, avalanche, mocked ingestors, FaceCheck privacy/HMAC/replay, API E2E, fail-closed `503`, zero-retention audit).
- `cargo clippy` passes with zero warnings.
- All 3 pure crates compile cleanly to `wasm32-unknown-unknown`.

- [ ] **Step 4: Commit Task 9**

```bash
git add -- crates/digitalterrakey-server/tests/zero_retention_audit.rs LICENSE README.md CONTRIBUTING.md SECURITY.md .github/CODEOWNERS .github/workflows/ci.yml
git commit -m "chore(oss): add zero-retention audit, Apache-2.0 open-source docs, CODEOWNERS, and CI"
```
