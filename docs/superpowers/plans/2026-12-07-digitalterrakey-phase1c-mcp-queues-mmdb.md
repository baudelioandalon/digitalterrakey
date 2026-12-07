# DigitalTerraKey Phase 1C (MCP Public Server, Offline 0-PII MMDB, 3 Priority Queues, Anti-Bias Basins & 1st-Person Fish Telemetry) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Implement the open-source `crates/digitalterrakey-mcp` JSON-RPC 2.0 (`2025-03-26`) + SSE `1 Hz` MCP server mounted at `/mcp` (`64 KiB` body limit), offline zero-PII `.mmdb` IP geolocation with trusted-proxy parsing, 3 isolated priority queues with RAM IP token-bucket rate limiting, stateless Ed25519 `dtk_stream_*` / `dtk_live_*` tokens with RAM revocation checks, anti-bias `basins_merkle_root` (max 1 BLAKE3 leaf per basin per tick), enriched `DigitalPulseStream` first-person Fish navigation telemetry (`PulseEnd`, `birth_existence_seq`, `ecg_amplitude`), `/v1/health/metrics`, strict configurable CORS, and extended `zero_retention_audit` verification.

**Architecture:** `digitalterrakey-domain` and `digitalterrakey-crypto` provide the WASM-pure contracts, `BasinMerkleTree`, Ed25519 stateless tokens, and `SignedBioSnapshotReceipt`. `digitalterrakey-wave` tracks active `River`/`Lake` basin rates (`observed_hz`) and collapses each basin's pulses into at most 1 aggregated leaf per tick. `digitalterrakey-server` embeds `OfflineMmdbLocator` (pure-Rust `maxminddb`), 3 isolated `tokio::sync::mpsc` priority queues (`physical`, `verified`, `public_mcp` with RAM `RamIpTokenBucket`), and stateless token/revocation checks in `AppState`, exposing them through a trait adapter implemented for the decoupled open-source `digitalterrakey-mcp` crate mounted on `/mcp`.

**Tech Stack:** Rust workspace (`2021` edition, `1.100.1`), `maxminddb = "0.33"`, `axum = "0.8"`, `tower-http = "0.6"`, `blake3 = "1.5"`, `ed25519-dalek = "2.1"`, `hmac = "0.12"`, `sha2 = "0.10"`, `sha3 = "0.10"`, `rusqlite = "0.32"`, `base64 = "0.22"`, `subtle = "2.6"`, `zeroize = "1.8"`.

**Spec:** `/Users/baudelio/Documents/ChatGPT/CRIPTOKEY/docs/superpowers/specs/2026-12-06-digitalterrakey-v1-distributed-mcp-design.md`

## Global Constraints

- Brand name is strictly `DigitalTerraKey` (zero occurrences of legacy branding outside `video/` and historical spec/plan files).
- Protocol version `ARCHITECT:v1.0.0`, structural catalog version `DTK_CATALOG:v1.0.0`, stream schema `DTK_STREAM:v1.0.0`, default world `DTK-W01`.
- Strict Zero-PII & Zero-DB at 1 Hz: never store public IP addresses, exact client coordinates `(lat, lon)`, raw API secrets, photos, biometrics, or names in SQLite or logs; `mmdb` IP geolocation quantizes strictly to coarse city (`~0.1 deg`, `Quadkey z=9`) and hashes IPs only per minute window (`ip_window_hash = BLAKE3("IP_WIN" || window_min || ip_bytes)`) before immediate discard.
- Strict Anti-Bias (`basins_merkle_root`): each MCP basin (`River` or `Lake`) contributes at most **1 BLAKE3 leaf per tick** regardless of how many pulses it received in that second; physical oceanic buoys (`physical_tx`) can never be starved by public MCP floods (`public_mcp_tx`).
- MCP JSON-RPC 2.0 (`2025-03-26`) on `POST /mcp` (max `64 KiB` body limit) and `GET /mcp` SSE (`catalog_sync` handshake followed by `1 Hz` `tick_delta`), implementing the exact 5 tools (`dtk_push_pulse`, `dtk_push_facecheck_pulse`, `dtk_register_basin`, `dtk_get_earth_key_pulse`, `dtk_get_catalog_and_live_state`) and 5 `dtk://` resources (`dtk://genesis`, `dtk://catalog/v1`, `dtk://pulse/latest`, `dtk://basins/live`, `dtk://school/active`).
- `--mode relay` remains strictly read-only (`403 RELAY_READ_ONLY` on HTTP mutations and JSON-RPC error `-32003 RELAY_READ_ONLY` on mutating MCP tools `dtk_push_pulse`, `dtk_push_facecheck_pulse`, `dtk_register_basin`, while allowing read-only MCP discovery/reads and `GET /mcp` SSE once synced).
- `digitalterrakey-domain`, `digitalterrakey-crypto`, and `digitalterrakey-wave` MUST compile cleanly for `wasm32-unknown-unknown`.
- Workspace must pass `cargo clippy --workspace --all-targets -- -D warnings` with 0 warnings and `./scripts/verify_all.sh` exiting `0`.
- Explicit Git staging (`git add -- <files>`) and clean imperative commits with zero AI references.

---

### Task 1: Domain Contracts, `BasinMerkleTree`, Stateless Ed25519 Tokens & `SignedBioSnapshotReceipt` (`digitalterrakey-domain` & `digitalterrakey-crypto`)

**Files:**
- Modify: `crates/digitalterrakey-domain/src/tide.rs`
- Modify: `crates/digitalterrakey-domain/src/catalog.rs`
- Modify: `crates/digitalterrakey-crypto/src/fragment.rs`
- Modify: `crates/digitalterrakey-crypto/src/merkle.rs`
- Modify: `crates/digitalterrakey-crypto/src/beacon.rs`
- Modify: `crates/digitalterrakey-crypto/src/lib.rs`

**Interfaces:**
- Consumes: `TwoCharFragment`, `WaterBodyKind`, `BioSnapshotReceipt`, `BeaconSigner`, `ARCHITECT_DOMAIN_PREFIX`
- Produces:
  - `FaceCheckEventKind::PulseEnd` (`"pulse_end"`)
  - `BasinPulseInput`, `BasinTickState`, `BasinRegistrationRequest`, `BasinRegistrationResult`
  - `StreamDeltaPayload` fields: `basins_merkle_root: String`, `active_basins: Vec<BasinTickState>` (retaining `active_basins_count`, `active_buoys_count`, `active_fish_count`, `traveling_fragments`, `active_school_delta`)
  - `ActiveFishDelta` fields: `birth_existence_seq: u64`, `ecg_amplitude: f64` (`#[serde(default)]` for backwards compatibility)
  - `StatelessTokenClaims`, `SignedBioSnapshotReceipt`
  - `BasinMerkleTree::from_basin_states(&[BasinTickState])`, `hash_basin_batch_mix([u8; 32], &[u8; 32]) -> [u8; 32]`
  - `BeaconSigner::mint_stateless_token(&self, prefix: &str, claims: &StatelessTokenClaims) -> Result<String, CryptoError>`
  - `verify_stateless_token(token: &str, public_key_hex: &str, now_sec: i64) -> Result<(String, StatelessTokenClaims), CryptoError>`
  - `BeaconSigner::sign_bio_receipt(&self, receipt: &BioSnapshotReceipt) -> Result<SignedBioSnapshotReceipt, CryptoError>`
  - `verify_bio_receipt(signed: &SignedBioSnapshotReceipt, public_key_hex: &str) -> Result<(), CryptoError>`

- [ ] **Step 1: Write failing unit tests in `digitalterrakey-domain` and `digitalterrakey-crypto`**

In `crates/digitalterrakey-domain/src/catalog.rs` (`mod tests`), add:
```rust
    #[test]
    fn basin_state_and_token_claims_roundtrip_with_pulse_end() {
        let pulse_json = serde_json::to_string(&crate::FaceCheckEventKind::PulseEnd).unwrap();
        assert_eq!(pulse_json, "\"pulse_end\"");

        let claim = StatelessTokenClaims {
            key_id: "key-basin-01".to_string(),
            client_name: "mx-river-agent".to_string(),
            basin_id: Some("river:mx-lerma".to_string()),
            scopes: vec!["mcp:push".to_string(), "stream:read".to_string()],
            issued_at_sec: 1_796_600_000,
            expires_at_sec: Some(1_896_600_000),
        };
        let encoded = serde_json::to_string(&claim).unwrap();
        let decoded: StatelessTokenClaims = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, claim);
    }
```

In `crates/digitalterrakey-crypto/src/lib.rs` (`mod part1_tests`), add:
```rust
    #[test]
    fn basin_merkle_tree_enforces_one_leaf_per_basin_per_tick() {
        let f1 = TwoCharFragment::new('1', 'a').unwrap();
        let f2 = TwoCharFragment::new('2', 'b').unwrap();
        let b1_first = BasinTickState {
            basin_id: "river:public-global".into(),
            display_name: "Global Public River".into(),
            kind: WaterBodyKind::River,
            approx_city: Some("Guadalajara".into()),
            approx_country: Some("MX".into()),
            approx_lat: Some(20.7),
            approx_lon: Some(-103.3),
            observed_hz: 1.0,
            expected_hz: 1.0,
            current_fragment: f1.clone(),
            leaf_hash_hex: hex::encode(compute_basin_leaf_digest("river:public-global", b"evt1", 1000)),
            last_event_at_ms: 1000,
        };
        let b1_dup = BasinTickState {
            observed_hz: 2.0,
            current_fragment: f2,
            leaf_hash_hex: hex::encode(compute_basin_leaf_digest("river:public-global", b"evt2", 1200)),
            last_event_at_ms: 1200,
            ..b1_first.clone()
        };
        let t_one = BasinMerkleTree::from_basin_states(&[b1_dup.clone()]);
        let t_dedup = BasinMerkleTree::from_basin_states(&[b1_first, b1_dup]);
        assert_eq!(
            t_one.root(),
            t_dedup.root(),
            "duplicate basin_id within one tick must collapse to 1 leaf"
        );
        assert_eq!(t_dedup.leaf_count(), 1);
    }

    #[test]
    fn stateless_token_and_bio_receipt_sign_and_verify_fail_closed() {
        let signer = BeaconSigner::from_seed([91u8; 32]);
        let pk = signer.public_key_hex();
        let claims = StatelessTokenClaims {
            key_id: "k-stream-1".into(),
            client_name: "hydro-node".into(),
            basin_id: Some("lake:chapala".into()),
            scopes: vec!["mcp:push".into()],
            issued_at_sec: 1_796_600_000,
            expires_at_sec: Some(1_796_603_600),
        };
        let token = signer.mint_stateless_token(DTK_STREAM_TOKEN_PREFIX, &claims).unwrap();
        assert!(token.starts_with("dtk_stream_"));

        let (prefix, verified) = verify_stateless_token(&token, &pk, 1_796_600_100).unwrap();
        assert_eq!(prefix, "dtk_stream_");
        assert_eq!(verified, claims);
        assert!(verify_stateless_token(&token, &pk, 1_796_603_601).is_err(), "expired token must fail");
        let mut tampered = token.clone();
        let last = if tampered.ends_with('a') { 'b' } else { 'a' };
        tampered.pop();
        tampered.push(last);
        assert!(verify_stateless_token(&tampered, &pk, 1_796_600_100).is_err());

        let receipt = BioSnapshotReceipt {
            receipt_id: "rcpt-1".into(),
            fish_id: "a".repeat(64),
            event_kind: FaceCheckEventKind::Birth,
            identity_tier: IdentityTier::KycIdVerified,
            extracted_fragment: TwoCharFragment::new('4', 'c').unwrap(),
            tick_unix_sec: 1_796_600_010,
            pulse_hash: "b".repeat(64),
            occurred_at_ms: 1_796_600_010_000,
        };
        let mut signed = signer.sign_bio_receipt(&receipt).unwrap();
        assert!(verify_bio_receipt(&signed, &pk).is_ok());
        signed.receipt.occurred_at_ms += 1;
        assert!(verify_bio_receipt(&signed, &pk).is_err());
    }
```

- [ ] **Step 2: Run tests to verify RED phase**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-domain -p digitalterrakey-crypto`
Expected: FAIL (missing `PulseEnd`, `BasinTickState`, `StatelessTokenClaims`, `BasinMerkleTree`, `mint_stateless_token`, `sign_bio_receipt`).

- [ ] **Step 3: Implement domain types, `BasinMerkleTree`, and crypto token/receipt helpers**

1. `crates/digitalterrakey-domain/src/tide.rs`:
   - Add `PulseEnd` to `FaceCheckEventKind`:
     ```rust
     pub enum FaceCheckEventKind {
         Birth,
         Heartbeat,
         Consume,
         PulseEnd,
     }
     ```
2. `crates/digitalterrakey-domain/src/catalog.rs`:
   - Add constants `DTK_STREAM_TOKEN_PREFIX: &str = "dtk_stream_";` and `DTK_LIVE_TOKEN_PREFIX: &str = "dtk_live_";`.
   - Add `BasinTickState`, `BasinRegistrationRequest`, `BasinRegistrationResult`, `StatelessTokenClaims`, `SignedBioSnapshotReceipt`:
     ```rust
     #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
     #[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
     pub struct BasinTickState {
         pub basin_id: String,
         pub display_name: String,
         pub kind: WaterBodyKind,
         pub approx_city: Option<String>,
         pub approx_country: Option<String>,
         pub approx_lat: Option<f64>,
         pub approx_lon: Option<f64>,
         pub observed_hz: f64,
         pub expected_hz: f64,
         pub current_fragment: TwoCharFragment,
         pub leaf_hash_hex: String,
         pub last_event_at_ms: i64,
     }

     #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
     #[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
     #[serde(deny_unknown_fields)]
     pub struct BasinRegistrationRequest {
         pub basin_id: String,
         pub display_name: String,
         pub kind: WaterBodyKind,
         pub expected_hz: f64,
         #[serde(default)]
         pub approx_city: Option<String>,
         #[serde(default)]
         pub approx_country: Option<String>,
         #[serde(default)]
         pub approx_lat: Option<f64>,
         #[serde(default)]
         pub approx_lon: Option<f64>,
     }

     #[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
     #[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
     pub struct StatelessTokenClaims {
         pub key_id: String,
         pub client_name: String,
         pub basin_id: Option<String>,
         pub scopes: Vec<String>,
         pub issued_at_sec: i64,
         pub expires_at_sec: Option<i64>,
     }

     #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
     #[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
     pub struct BasinRegistrationResult {
         pub basin: StreamBasinSpec,
         pub stream_token: String,
         pub key_id: String,
         pub beacon_pubkey_hex: String,
     }

     #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
     #[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
     pub struct SignedBioSnapshotReceipt {
         pub receipt: crate::BioSnapshotReceipt,
         pub beacon_pubkey_hex: String,
         pub receipt_hash_hex: String,
         pub signature_hex: String,
     }
     ```
   - Add `#[serde(default)] pub birth_existence_seq: u64` and `#[serde(default = "default_ecg_amplitude")] pub ecg_amplitude: f64` (`1.0`) to `ActiveFishDelta`.
   - Add `#[serde(default)] pub basins_merkle_root: String` and `#[serde(default)] pub active_basins: Vec<BasinTickState>` to `StreamDeltaPayload`.
   - Update existing test struct literals in `catalog.rs` and `ring_stream.rs` for the added fields cleanly.
3. `crates/digitalterrakey-crypto/src/fragment.rs`:
   - Handle `FaceCheckEventKind::PulseEnd => b"pulse_end"`.
   - Add `pub fn compute_basin_leaf_digest(basin_id: &str, payload_hash: &[u8], occurred_at_ms: i64) -> [u8; 32]` (BLAKE3 with domain prefix `DIGITALTERRAKEY:ARCH:v1:BASIN_PULSE`, used by `merkle` and MCP push).
4. `crates/digitalterrakey-crypto/src/merkle.rs`:
   - Add `BasinMerkleTree` (`from_basin_states(&[BasinTickState])`: sorts by `basin_id`, deduplicates by `basin_id` keeping the latest entry per `basin_id` by `last_event_at_ms`/`leaf_hash_hex` so **1 basin = max 1 leaf/tick**, exposes `.root() -> [u8; 32]`, `.leaf_count() -> usize`). Empty input computes `BLAKE3("{ARCHITECT_DOMAIN_PREFIX}:EMPTY_BASINS")`.
   - Add `pub fn hash_basin_batch_mix(base_tide_hash: [u8; 32], basins_merkle_root: &[u8; 32]) -> [u8; 32]` mixing `base_tide_hash` and `basins_merkle_root` via domain-separated BLAKE3 (`{ARCHITECT_DOMAIN_PREFIX}:BASIN_BATCH_MIX`).
5. `crates/digitalterrakey-crypto/src/beacon.rs`:
   - Implement `BeaconSigner::mint_stateless_token`, `verify_stateless_token` (using `base64::engine::general_purpose::URL_SAFE_NO_PAD`, domain-separated BLAKE3 `{ARCHITECT_DOMAIN_PREFIX}:STATELESS_TOKEN`, `verify_strict`, and `expires_at_sec` check against `now_sec`). Note: add `serde_json.workspace = true` to `digitalterrakey-crypto/Cargo.toml` if needed (check WASM compat: `serde_json` compiles cleanly on `wasm32-unknown-unknown`).
   - Implement `BeaconSigner::sign_bio_receipt` & `verify_bio_receipt` (domain `{ARCHITECT_DOMAIN_PREFIX}:BIO_RECEIPT`, BLAKE3 + strict Ed25519).

- [ ] **Step 4: Run tests + wasm checks to verify GREEN phase**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-domain -p digitalterrakey-crypto && cargo check --target wasm32-unknown-unknown -p digitalterrakey-domain --no-default-features && cargo check --target wasm32-unknown-unknown -p digitalterrakey-crypto`
Expected: PASS, 0 warnings.

- [ ] **Step 5: Commit Task 1**

```bash
git add -- crates/digitalterrakey-domain/src/tide.rs crates/digitalterrakey-domain/src/catalog.rs crates/digitalterrakey-crypto/Cargo.toml crates/digitalterrakey-crypto/src/fragment.rs crates/digitalterrakey-crypto/src/merkle.rs crates/digitalterrakey-crypto/src/beacon.rs crates/digitalterrakey-crypto/src/lib.rs crates/digitalterrakey-server/src/ring_stream.rs
git commit -m "feat(domain,crypto): add basin merkle trees, stateless Ed25519 tokens, and signed bio receipts"
```

---

### Task 2: Offline Zero-PII MMDB Locator (`digitalterrakey-server/src/mmdb.rs`)

**Files:**
- Modify: `Cargo.toml`
- Modify: `crates/digitalterrakey-server/Cargo.toml`
- Create: `crates/digitalterrakey-server/src/mmdb.rs`
- Modify: `crates/digitalterrakey-server/src/lib.rs`

**Interfaces:**
- Consumes: `maxminddb`, `blake3`, `digitalterrakey_wave::lat_lon_zoom_to_quadkey`
- Produces:
  - `IpGeoCoarseLocation` (`approx_city: Option<String>`, `approx_country: Option<String>`, `approx_lat: f64`, `approx_lon: f64`, `quadkey_z9: u64`, `precision_km: f64`)
  - `MmdbStatus` (`loaded: bool`, `database_type: Option<String>`)
  - `OfflineMmdbLocator::empty(trusted_proxies: Vec<IpAddr>)`
  - `OfflineMmdbLocator::from_path(path: Option<&str>, trusted_proxies: Vec<IpAddr>) -> Result<Self, String>`
  - `OfflineMmdbLocator::from_bytes(bytes: Vec<u8>, trusted_proxies: Vec<IpAddr>) -> Result<Self, String>` (for tests & embedded buffers)
  - `OfflineMmdbLocator::extract_client_ip(peer_ip: Option<IpAddr>, headers: &HeaderMap, &self) -> Option<IpAddr>`
  - `OfflineMmdbLocator::resolve_and_discard(&self, ip: Option<IpAddr>, window_minute: i64) -> (String, Option<IpGeoCoarseLocation>)`
  - Test helper `build_test_city_mmdb(entries: &[(&str, &str, &str, f64, f64)]) -> Vec<u8>` (builds a genuine spec-compliant MaxMind DB v2 binary buffer in RAM in Rust without external files!)

- [ ] **Step 1: Add `maxminddb = "0.33"` to `Cargo.toml` & `crates/digitalterrakey-server/Cargo.toml`, and create `mmdb.rs` test skeleton**

Write unit tests in `crates/digitalterrakey-server/src/mmdb.rs`:
1. `mmdb_resolves_city_quantizes_coordinates_and_never_retains_ip` (builds an in-memory MMDB v2 binary via `build_test_city_mmdb`, resolves `203.0.113.42` → Guadalajara `20.6667, -103.3333` quantized to `20.7, -103.3`, `quadkey_z9`, verifies `ip_window_hash` is 64-hex and rotates across minutes without containing the raw IP, and `Debug` output never exposes IPs).
2. `trusted_proxies_guards_against_forwarded_for_spoofing` (untrusted peer ignores `X-Forwarded-For`; trusted peer `10.0.0.1` accepts left-most non-proxy `X-Forwarded-For` / `CF-Connecting-IP`).
3. `empty_mmdb_locator_hashes_ip_and_returns_none_geo`.

- [ ] **Step 2: Run test to verify RED phase**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-server mmdb::tests`
Expected: FAIL (`mmdb` module not defined).

- [ ] **Step 3: Implement `OfflineMmdbLocator` and `build_test_city_mmdb`**

Ensure:
- Reads `.mmdb` bytes once into `Arc<maxminddb::Reader<Vec<u8>>>` at startup (<0.1 ms lookup in RAM, zero disk reads after startup).
- Coordinate quantization: `(lat * 10.0).round() / 10.0`, `(lon * 10.0).round() / 10.0`, `precision_km: 11.1`, `quadkey_z9: lat_lon_zoom_to_quadkey(approx_lat, approx_lon, 9)`.
- Zero IP strings stored in `IpGeoCoarseLocation` or emitted via `tracing`!

- [ ] **Step 4: Run tests to verify GREEN phase**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-server mmdb::tests`
Expected: PASS, 0 warnings.

- [ ] **Step 5: Commit Task 2**

```bash
git add -- Cargo.toml Cargo.lock crates/digitalterrakey-server/Cargo.toml crates/digitalterrakey-server/src/mmdb.rs crates/digitalterrakey-server/src/lib.rs
git commit -m "feat(server): add zero-PII offline RAM MMDB locator with coarse quantization and trusted proxy validation"
```

---

### Task 3: 3 Isolated Priority Queues, RAM Token Bucket, `catalog_basins` & Revocations (`digitalterrakey-server/src/queues.rs`, `catalog.rs`, `state.rs`)

**Files:**
- Create: `crates/digitalterrakey-server/src/queues.rs`
- Modify: `crates/digitalterrakey-server/src/catalog.rs`
- Modify: `crates/digitalterrakey-server/src/state.rs`
- Modify: `crates/digitalterrakey-server/src/lib.rs`

**Interfaces:**
- Consumes: `IngestMessage` (`digitalterrakey-ingestors`), `BasinPulseInput`, `StreamBasinSpec`, `OfflineMmdbLocator`
- Produces:
  - `QueueIngestItem` (wraps `IngestMessage` plus `BasinPulse(BasinPulseInput)` for the priority loop)
  - `PriorityIngestQueues` with 3 isolated channels:
    - `physical_tx: mpsc::Sender<IngestMessage>` (4096)
    - `verified_tx: mpsc::Sender<PriorityMessage>` (1024)
    - `public_mcp_tx: mpsc::Sender<PriorityMessage>` (512)
  - `RamIpTokenBucket` (bounded `MAX_BUCKET_KEYS = 8192`, burst capacity `10.0`, refill rate `2.0/s`, `allow(&mut self, ip_window_hash: &str, now_ms: i64) -> bool`)
  - `DtkCatalogStore::upsert_basin(&self, spec: &StreamBasinSpec)`
  - `DtkCatalogStore::insert_access_control_key(&self, key_id: &str, client_name: &str, token_sha256: &str, scopes: &[String])`
  - `DtkCatalogStore::revoke_access_key(&self, key_id: &str)`
  - `DtkCatalogStore::list_revoked_key_ids(&self) -> Result<HashSet<String>, CatalogError>`
  - `AppConfig` fields: `mmdb_path: Option<String>`, `trusted_proxies: Vec<IpAddr>`, `cors_origins: Vec<String>`
  - `AppState` fields/methods:
    - `mmdb: Arc<OfflineMmdbLocator>`
    - `verified_tx: mpsc::Sender<PriorityMessage>`, `verified_rx: Mutex<Option<mpsc::Receiver<PriorityMessage>>>`
    - `public_mcp_tx: mpsc::Sender<PriorityMessage>`, `public_mcp_rx: Mutex<Option<mpsc::Receiver<PriorityMessage>>>`
    - `mcp_rate_limiter: Mutex<RamIpTokenBucket>`
    - `revoked_key_ids: RwLock<HashSet<String>>`
    - `verify_stateless_stream_token(&self, bearer_or_raw: &str, required_scope: Option<&str>, now_sec: i64) -> Result<(String, StatelessTokenClaims), HttpError>`
    - `register_basin_and_mint_token(&self, req: BasinRegistrationRequest, client_name: &str) -> Result<BasinRegistrationResult, CatalogError>`
    - `revoke_access_key(&self, key_id: &str) -> Result<bool, CatalogError>`

- [ ] **Step 1: Write failing unit tests for `queues.rs`, `catalog.rs` basin/access-control methods, and `state.rs` token revocation**

Tests cover:
1. `ram_ip_token_bucket_rate_limits_bursts_refills_and_caps_memory` (burst 10 succeeds, 11th fails, refills after 1000ms, never exceeds `MAX_BUCKET_KEYS = 8192`).
2. `catalog_persists_basins_and_access_control_revocations` (roundtrip `upsert_basin`, `insert_access_control_key`, `revoke_access_key`, `list_revoked_key_ids` synced into `AppState::revoked_key_ids`).
3. `stateless_token_verification_and_revocation_in_ram` (`register_basin_and_mint_token` updates `state.cached_catalog` with the new basin, verifies `dtk_stream_*` in RAM, and `revoke_access_key` rejects subsequent use immediately).

- [ ] **Step 2: Run tests to verify RED phase**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-server queues::tests catalog::tests`
Expected: FAIL (missing `queues`, `upsert_basin`, `revoke_access_key`).

- [ ] **Step 3: Implement `queues.rs`, `catalog.rs` methods, and `state.rs` integrations**

Ensure `AppState::new` loads `mmdb`, `revoked_key_ids` from `catalog`, and initializes `verified_tx/rx` and `public_mcp_tx/rx` cleanly alongside `ingest_tx/rx` (`physical` queue `4096`). Notice `AppConfig::from_lookup` parses `DIGITALTERRAKEY_MMDB_PATH`, `DIGITALTERRAKEY_TRUSTED_PROXIES` (comma-separated valid `IpAddr`, failing closed if non-empty invalid IP), and `DIGITALTERRAKEY_CORS_ORIGINS` (comma-separated origins, default empty → default safe origins).

- [ ] **Step 4: Run tests to verify GREEN phase**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-server queues::tests catalog::tests`
Expected: PASS, 0 warnings.

- [ ] **Step 5: Commit Task 3**

```bash
git add -- crates/digitalterrakey-server/src/queues.rs crates/digitalterrakey-server/src/catalog.rs crates/digitalterrakey-server/src/state.rs crates/digitalterrakey-server/src/lib.rs
git commit -m "feat(server): add 3 isolated priority queues, RAM IP token bucket, and stateless token revocation"
```

---

### Task 4: Basin Runtime (`River`/`Lake` + `observed_hz`), Anti-Bias `basins_merkle_root`, Priority Loop & 1ª Persona `DigitalPulseStream` (`digitalterrakey-wave`, `ticker.rs`, `ring_stream.rs`)

**Files:**
- Modify: `crates/digitalterrakey-domain/src/tide.rs` (if needed for `BasinPulseInput` WASM type)
- Modify: `crates/digitalterrakey-wave/src/engine.rs`
- Modify: `crates/digitalterrakey-wave/src/lib.rs`
- Modify: `crates/digitalterrakey-server/src/ticker.rs`
- Modify: `crates/digitalterrakey-server/src/ring_stream.rs`
- Modify: `crates/digitalterrakey-server/src/main.rs`

**Interfaces:**
- Consumes: `BasinMerkleTree`, `hash_basin_batch_mix`, `BasinTickState`, `PriorityMessage`, `FaceCheckEventKind::PulseEnd`
- Produces:
  - `BasinPulseInput` (`basin_id`, `display_name`, `kind: WaterBodyKind`, `expected_hz`, `approx_city`, `approx_country`, `approx_lat`, `approx_lon`, `leaf_digest: [u8; 32]`, `fragment: TwoCharFragment`, `occurred_at_ms: i64`)
  - `WaveEngine::push_basin_pulse(&mut self, input: BasinPulseInput)`
  - `WaveEngine::active_basins_len(&self) -> usize`
  - `TickOutput::basins: Vec<BasinTickState>` (capped/deduped strictly to <= 1 leaf per `basin_id` per tick; bounded `MAX_ACTIVE_BASINS = 512`)
  - `ticker::spawn_priority_tick_loop(state, physical_rx, verified_rx, public_mcp_rx) -> JoinHandle<()>` (uses `tokio::select! { biased; ... }` prioritizing physical → verified → public_mcp)
  - `InMemoryRingSink::record_tick_with_basins(...)` (and keeping `record_tick(...)` delegating with `vec![]` so existing tests compile untouched!)
  - `ActiveFishEntry` tracks `birth_existence_seq: u64` and `flatlined_explicitly: bool` so `FaceCheckEventKind::PulseEnd` sets `FishPulseState::Flatline` (`ecg_amplitude = 0.0`) immediately.

- [ ] **Step 1: Write failing tests in `digitalterrakey-wave`, `ring_stream.rs`, and `ticker.rs`**

Tests cover:
1. `wave`: `basin_runtime_collapses_burst_to_single_leaf_per_tick_and_computes_observed_hz` (push 50 pulses into `river:public-global` before one `advance_tick` → `tick_out.basins` has `len() == 1`, `observed_hz >= 1.0`, deterministic aggregated leaf fragment).
2. `ring_stream`: `pulse_end_immediately_transitions_fish_to_flatline_and_tracks_birth_seq_and_basins` (birth records `birth_existence_seq = seq`, `ecg_amplitude = 1.0`; subsequent `PulseEnd` sets `FishPulseState::Flatline` and `ecg_amplitude = 0.0`; active basins populate `active_basins`, `basins_merkle_root`, and `traveling_fragments` with `source_kind = "basin"`).
3. `ticker`: `priority_loop_drains_physical_before_public_mcp_flood` (enqueue 500 `public_mcp` items + physical buoy update → physical message is processed with priority via `biased` selector).

- [ ] **Step 2: Run tests to verify RED phase**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-wave -p digitalterrakey-server`
Expected: FAIL.

- [ ] **Step 3: Implement `WaveEngine` basin tracking, `ticker` priority loop, and `ring_stream` basin + 1st-person Fish delta updates**

Note on `tide_batch_hash` in `ticker.rs`:
Compute `basins_merkle = BasinMerkleTree::from_basin_states(&tick_out.basins).root()`. If `!tick_out.basins.is_empty()`, set `effective_tide_hash = hash_basin_batch_mix(tick_out.tide_batch_hash, &basins_merkle)`; otherwise keep `tick_out.tide_batch_hash` unchanged so empty-basin pulses remain bitwise identical to Phase 1B.

- [ ] **Step 4: Run tests + WASM check to verify GREEN phase**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-wave -p digitalterrakey-server && cargo check --target wasm32-unknown-unknown -p digitalterrakey-wave`
Expected: PASS, 0 warnings.

- [ ] **Step 5: Commit Task 4**

```bash
git add -- crates/digitalterrakey-domain/src/tide.rs crates/digitalterrakey-domain/src/catalog.rs crates/digitalterrakey-wave/src/engine.rs crates/digitalterrakey-wave/src/lib.rs crates/digitalterrakey-server/src/ticker.rs crates/digitalterrakey-server/src/ring_stream.rs crates/digitalterrakey-server/src/main.rs
git commit -m "feat(wave,server): track live river/lake basin Hz, collapse 1 leaf/tick, and enrich 1st-person fish stream"
```

---

### Task 5: New Open-Source Crate `crates/digitalterrakey-mcp` (JSON-RPC 2.0 `2025-03-26`, 5 Tools, 5 `dtk://` Resources, SSE `1 Hz`)

**Files:**
- Modify: `Cargo.toml` (add `"crates/digitalterrakey-mcp"` to `members`)
- Create: `crates/digitalterrakey-mcp/Cargo.toml`
- Create: `crates/digitalterrakey-mcp/src/lib.rs`
- Create: `crates/digitalterrakey-mcp/src/protocol.rs`
- Create: `crates/digitalterrakey-mcp/src/router.rs`

**Interfaces:**
- Consumes: `digitalterrakey-domain`, `digitalterrakey-crypto`, `axum`, `tokio`, `futures-util`, `serde`, `serde_json`
- Produces:
  - `pub const MCP_PROTOCOL_VERSION: &str = "2025-03-26";`
  - `pub struct McpCallerContext { pub ip_window_hash: String, pub coarse_geo: Option<McpCoarseGeo>, pub bearer_token: Option<String>, pub api_key: Option<String>, pub fc_key_id: Option<String>, pub fc_timestamp: Option<i64>, pub fc_signature: Option<String> }`
  - `pub enum McpBackendError { RateLimited(String), Unauthorized(String), ForbiddenReadOnly(String), ReplayDetected(String), PrivacyViolation(String), QueueFull(String), NotSynced(String), NotFound(String), InvalidParams(String), Internal(String) }`
  - `pub trait DtkMcpBackend: Send + Sync + 'static` (returning boxed futures or via small `Pin<Box<dyn Future<...>>>` alias — avoids adding `async-trait` dependency!) with methods:
    - `is_read_only_relay(&self) -> bool`
    - `is_relay_synced(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>>`
    - `push_basin_pulse(&self, ctx: McpCallerContext, req: McpPushPulseInput) -> ...`
    - `push_facecheck_pulse(&self, ctx: McpCallerContext, raw_pulse_json: Value) -> ...`
    - `register_basin(&self, ctx: McpCallerContext, req: BasinRegistrationRequest) -> ...`
    - `get_earth_key_pulse(&self) -> ...`
    - `get_catalog_and_live_state(&self) -> ...`
    - `read_resource(&self, uri: &str) -> ...`
    - `subscribe_stream_deltas(&self) -> broadcast::Receiver<StreamDeltaEnvelope>`
  - `pub fn mcp_router<B: DtkMcpBackend>(backend: Arc<B>) -> Router` (or combined handlers `handle_mcp_post`, `handle_mcp_get_sse` accepting `State` / `Extension` so `digitalterrakey-server` mounts `/mcp` cleanly inside its `AppState` router!). Providing standalone handler functions + `mcp_router(backend)` gives both standalone open-source crate usability and seamless `AppState` mounting with `ConnectInfo` / `HeaderMap` extraction.

- [ ] **Step 1: Write failing unit tests inside `crates/digitalterrakey-mcp/src/lib.rs`**

Using a lightweight `MockMcpBackend`, test:
1. `initialize_ping_tools_list_and_resources_list_match_mcp_2025_03_26` (verifies exact 5 tool names: `dtk_push_pulse`, `dtk_push_facecheck_pulse`, `dtk_register_basin`, `dtk_get_earth_key_pulse`, `dtk_get_catalog_and_live_state`, and exact 5 resource URIs: `dtk://genesis`, `dtk://catalog/v1`, `dtk://pulse/latest`, `dtk://basins/live`, `dtk://school/active`).
2. `tools_call_and_resources_read_dispatch_and_map_relay_read_only_error_code` (`-32003` on mutating tool in relay mode, valid JSON-RPC `result` on read tools and resources).
3. `mcp_sse_stream_emits_catalog_sync_followed_by_tick_delta`.

- [ ] **Step 2: Run tests to verify RED phase**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-mcp`
Expected: FAIL (crate does not exist / compiles fails).

- [ ] **Step 3: Implement `crates/digitalterrakey-mcp`**

Keep `protocol.rs` (JSON-RPC 2.0 structs + tool JSON schemas + tool/resource metadata) and `router.rs` (`POST` dispatcher + `GET` `text/event-stream` SSE sending initial `event: catalog_sync` then `event: tick_delta`) crisp, zero-copy-friendly, and clippy-clean.

- [ ] **Step 4: Run tests to verify GREEN phase**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-mcp && cargo clippy -p digitalterrakey-mcp --all-targets -- -D warnings`
Expected: PASS, 0 warnings.

- [ ] **Step 5: Commit Task 5**

```bash
git add -- Cargo.toml crates/digitalterrakey-mcp/Cargo.toml crates/digitalterrakey-mcp/src/lib.rs crates/digitalterrakey-mcp/src/protocol.rs crates/digitalterrakey-mcp/src/router.rs
git commit -m "feat(mcp): create open-source digitalterrakey-mcp crate with JSON-RPC 2025-03-26, 5 tools, dtk:// resources, and 1Hz SSE"
```

---

### Task 6: Server Wiring — Mount `/mcp` (`64 KiB` limit), `delta_tx` SSE Stream, Explicit CORS, `/v1/health/metrics` & Relay MCP Gate (`digitalterrakey-server`)

**Files:**
- Modify: `crates/digitalterrakey-server/Cargo.toml`
- Create: `crates/digitalterrakey-server/src/mcp_adapter.rs`
- Modify: `crates/digitalterrakey-server/src/state.rs` (add `delta_tx: broadcast::Sender<StreamDeltaEnvelope>`, `mcp_drop_count: AtomicU64`, `rate_limit_drop_count: AtomicU64`, `verified_queue_count`, etc.)
- Modify: `crates/digitalterrakey-server/src/ticker.rs` (publish `StreamDeltaEnvelope` to `state.delta_tx` on every tick)
- Modify: `crates/digitalterrakey-server/src/relay.rs` (publish verified `StreamDeltaEnvelope` to `state.delta_tx` in `ingest_verified_frame` and expose `state.mcp_backend()` compatible read-only state!)
- Modify: `crates/digitalterrakey-server/src/routes/public.rs` (add `GET /v1/health/metrics`)
- Modify: `crates/digitalterrakey-server/src/routes/mod.rs` (mount `/mcp` POST with `DefaultBodyLimit::max(64 * 1024)` + `/mcp` GET SSE, allow read-only `POST /mcp` past `reject_relay_mutations` since `DtkMcpBackend` enforces `-32003 RELAY_READ_ONLY` on mutating MCP calls, add `/v1/health/metrics` to router + `ApiDoc`, configure explicit CORS via `build_cors_layer(&state.config.cors_origins)`)
- Modify: `crates/digitalterrakey-server/src/lib.rs`
- Modify: `crates/digitalterrakey-server/src/main.rs` (use `into_make_service_with_connect_info::<SocketAddr>()` for real peer IP extraction without retaining IPs)

**Interfaces:**
- Consumes: `digitalterrakey_mcp`, `OfflineMmdbLocator`, `PriorityIngestQueues`, `SignedBioSnapshotReceipt`
- Produces:
  - `AppMcpAdapter` implementing `DtkMcpBackend` for `Arc<AppState>`
  - `GET /v1/health/metrics` (`HealthMetricsResponse` with `existence_seq`, `elapsed_since_genesis_sec`, `active_buoys`, `active_basins`, `active_fish`, `physical_queue_depth`, `verified_queue_depth`, `public_mcp_queue_depth`, `rate_limited_drops`, `archive_pulses_to_sqlite`, `node_mode`)
  - Explicit CORS policy (`https://digitalterrakey.com`, `https://www.digitalterrakey.com`, `http://localhost:3000`, `http://localhost:8080`, `http://127.0.0.1:8080`, or configured `DIGITALTERRAKEY_CORS_ORIGINS` list; `"*"` permits any origin).

- [ ] **Step 1: Write failing unit & integration tests**

In `crates/digitalterrakey-server/tests/api_integration.rs`:
1. `mcp_endpoint_enforces_64kib_limit_rate_limit_mmdb_and_stateless_basin_lifecycle`:
   - `POST /mcp` body > 64 KiB returns HTTP `413 Payload Too Large`.
   - `POST /mcp` `dtk_push_pulse` to `river:public-global` succeeds (`200 OK`), attaches coarse MMDB geo fragment, rate-limits after burst of 10 (`-32029`), and verifies anti-bias (multiple pushes → 1 leaf in `basins_merkle_root`).
   - `POST /mcp` `dtk_register_basin` (`kind = "lake"`) issues valid `dtk_stream_*` token, updates `GET /v1/catalog/v1`, accepts authenticated pushes via `verified_tx`, and revocation rejects subsequent use immediately.
   - `POST /mcp` `dtk_push_facecheck_pulse` accepts `birth` and `pulse_end`, returns Ed25519-signed `SignedBioSnapshotReceipt` verifiable via `verify_bio_receipt`, and reflects `ACTIVE` → `FLATLINE` (`ecg_amplitude = 0.0`) in `dtk://school/active` and `/v1/stream/snapshot`.
2. Update/verify `GET /v1/health/metrics` & `openapi_spec_exposes_all_documented_paths` + explicit CORS header checks (`https://digitalterrakey.com` allowed, unknown origin blocked when default policy active).

- [ ] **Step 2: Run tests to verify RED phase**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-server --test api_integration mcp_endpoint`
Expected: FAIL.

- [ ] **Step 3: Implement `mcp_adapter.rs`, `delta_tx` publishing, `/v1/health/metrics`, CORS, and `/mcp` mounting**

Check lock discipline carefully: never hold any Mutex/RwLock across `.await` or blocking operations; reuse `AppState` helpers cleanly. Note for `reject_relay_mutations`: allow `POST /mcp` through HTTP middleware so JSON-RPC `initialize`, `tools/list`, `resources/list`, `resources/read`, and `dtk_get_*` work on Relay nodes while mutating MCP calls fail inside `AppMcpAdapter` with `-32003 RELAY_READ_ONLY`; all other non-`GET`/non-`HEAD` REST routes still return `403 RELAY_READ_ONLY`. Keep `relay_mode_enforces_503_before_sync_and_403_read_only_on_mutations` testing REST routes (all still `403`) plus add assertion for `POST /mcp` read vs write in relay mode!

- [ ] **Step 4: Run tests to verify GREEN phase**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-server`
Expected: PASS, 0 warnings.

- [ ] **Step 5: Commit Task 6**

```bash
git add -- crates/digitalterrakey-server/Cargo.toml crates/digitalterrakey-server/src/mcp_adapter.rs crates/digitalterrakey-server/src/state.rs crates/digitalterrakey-server/src/ticker.rs crates/digitalterrakey-server/src/relay.rs crates/digitalterrakey-server/src/routes/public.rs crates/digitalterrakey-server/src/routes/mod.rs crates/digitalterrakey-server/src/lib.rs crates/digitalterrakey-server/src/main.rs crates/digitalterrakey-server/tests/api_integration.rs
git commit -m "feat(server): mount /mcp JSON-RPC+SSE, /v1/health/metrics, strict CORS, and 64KiB body guard"
```

---

### Task 7: Extended Zero-Retention PII/IP Audit, Relay SSE & Priority Starvation E2E + Full Verification Gate

**Files:**
- Modify: `crates/digitalterrakey-server/tests/zero_retention_audit.rs`
- Modify: `crates/digitalterrakey-server/tests/api_integration.rs`
- Modify: `scripts/verify_all.sh` (verify all 5+ checks stay up-to-date and cover `digitalterrakey-mcp`)

**Interfaces:**
- Verifies complete Phase 1C end-to-end invariants across all crates (`--workspace --release`, strict clippy `-D warnings`, and all 3 `wasm32-unknown-unknown` crates).

- [ ] **Step 1: Extend `zero_retention_audit.rs` & `api_integration.rs`**

1. In `crates/digitalterrakey-server/tests/zero_retention_audit.rs`:
   - Exercise `POST /mcp` (`dtk_push_pulse` with sentinel public IP `198.51.100.77` over `X-Forwarded-For` from trusted proxy `127.0.0.1` + in-memory MMDB DB + secret payload text `"SECRET_RAW_PROMPT_TOKEN"`, plus `dtk_push_facecheck_pulse` `birth` & `pulse_end`).
   - Run 2 ticks in streaming mode (`archive_pulses_to_sqlite = false`) and inspect ALL tables in both `PublicStore` and `DtkCatalogStore`: assert `0` occurrences of `"198.51.100.77"`, `"SECRET_RAW_PROMPT_TOKEN"`, `"public_pulses"` rows (`0`), or unquantized MMDB coordinates (`"19.4326"` vs coarse `"19.4"`).
2. In `crates/digitalterrakey-server/tests/api_integration.rs`:
   - Add live TCP test `live_tcp_mcp_sse_emits_catalog_sync_and_1hz_tick_delta_and_anti_bias` confirming real HTTP SSE stream (`GET /mcp` with `Accept: text/event-stream`) delivers `event: catalog_sync` followed by `event: tick_delta` carrying `DTK_STREAM:v1.0.0`, `basins_merkle_root`, and `active_school_delta` (`birth_existence_seq`, `ecg_amplitude`), and that Primary → Relay also serves `GET /mcp` SSE after sync while blocking `dtk_push_pulse` with `-32003`.

- [ ] **Step 2: Run full workspace verification gate**

Run: `/Users/baudelio/Documents/ChatGPT/CRIPTOKEY/scripts/verify_all.sh`
Expected: Exit `0`, 0 failures, 0 warnings, all 3 WASM targets pass.

- [ ] **Step 3: Commit Task 7**

```bash
git add -- crates/digitalterrakey-server/tests/zero_retention_audit.rs crates/digitalterrakey-server/tests/api_integration.rs scripts/verify_all.sh
git commit -m "test(server,mcp): add zero-retention IP/MCP audit and live SSE catalog_sync/tick_delta E2E coverage"
```
