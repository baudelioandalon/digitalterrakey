# DigitalTerraKey Phase 1B — Structural Catalog, Zero-DB Streaming Core, Global Bulk Buoys & Verifying Relay Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Upgrade DigitalTerraKey Core from a single-node SQLite-per-tick prototype with 8 static buoys into a zero-DB real-time streaming engine (`DTK_STREAM:v1.0.0`) backed by a `< 5 MB` signed structural catalog (`DTK_CATALOG:v1.0.0`), Day-0 / Existence-Number genesis identity (`DTK-W01`), real global bulk ocean buoy ingestors (~787 NOAA NDBC + 303 CO-OPS + USGS), and an open-source verifying `--mode relay` node.

**Architecture:** Strictly decouple static structural world metadata (`DtkCatalogStore` — 7 versioned structural tables with SHA-256 migrations and fail-closed `world_genesis` key verification) from live 1 Hz streaming telemetry (`InMemoryRingSink` — bounded RAM ring buffers with zero disk writes during the 1 Hz tick loop). Bulk ingestors dynamically register and feed up to `2,048` real global buoys into `WaveEngine`, while open-source `--mode relay` nodes verify every incoming `Ed25519` pulse in RAM before fanning out `WS /v1/stream` to downstream clients.

**Tech Stack:** Rust (`edition 2021`, Rust `1.100.1+`), `wasm32-unknown-unknown`, `axum 0.8`, `tokio 1.43`, `rusqlite 0.32` (structural catalog + optional legacy archive), `reqwest 0.12`, `tokio-tungstenite 0.26`, `futures-util 0.3`, `ed25519-dalek 2.1`, `blake3 1.5`, `sha3 0.10`, `utoipa 5.3`, `wiremock 0.6`.

**Spec:** `docs/superpowers/specs/2026-12-06-digitalterrakey-v1-distributed-mcp-design.md`

## Global Constraints

- Always prefix Cargo commands with `export PATH="$HOME/.cargo/bin:$PATH"`.
- Pure WASM crates (`digitalterrakey-domain --no-default-features`, `digitalterrakey-crypto`, `digitalterrakey-wave`) MUST continue compiling cleanly to `wasm32-unknown-unknown` with `0` warnings.
- Binary signing compatibility with `ARCHITECT:v1.0.0` (`DIGITALTERRAKEY:ARCH:v1`) MUST remain unbroken; all 52 existing workspace tests MUST continue passing with zero regressions.
- Zero secrets, zero raw PII, zero raw IPs, and zero 1 Hz historical pulse bloat in the structural catalog (`< 5 MB`).
- Explicit Git staging ONLY (`git add -- <specific-files>`), concise imperative commits with zero AI references, verified against `origin/main`.
- Cargo 1.100.1 strict workspace warnings: every crate inherits `license.workspace = true`, `homepage.workspace = true`, `repository.workspace = true`; never add unused `[workspace.dependencies]`.

---

## File Structure Map

| File | Action | Responsibility |
|---|---|---|
| `crates/digitalterrakey-domain/src/catalog.rs` | Create | Pure WASM types for `DTK_CATALOG:v1.0.0`, `DTK_STREAM:v1.0.0`, `WorldGenesis`, `FishSpeciesSpec`, `FishSchoolSpec`, `EcosystemTaxonomy`, `StreamBasinSpec`, `WaterBodyKind`, `FishPulseState`, `SignedCatalogManifest`, `StreamDeltaEnvelope`, `TravelingFragmentDelta`, `ActiveFishDelta`. |
| `crates/digitalterrakey-domain/src/lib.rs` | Modify | Export `pub mod catalog; pub use catalog::*;` and add domain validation tests. |
| `crates/digitalterrakey-wave/src/engine.rs` | Modify | Add bounded dynamic buoy registration (`MAX_DYNAMIC_BUOYS = 2048`, `register_or_update_buoy_origin`) preserving monotonic timestamps and WASM compatibility. |
| `crates/digitalterrakey-ingestors/src/buoys.rs` | Modify | Add real bulk parsers & fetchers: `parse_ndbc_latest_obs_bulk`, `fetch_ndbc_latest_obs_bulk`, `parse_coops_stations_bulk`, `fetch_coops_stations_bulk`, `parse_usgs_all_hour_bulk`, `fetch_usgs_all_hour_bulk`. |
| `crates/digitalterrakey-ingestors/src/lib.rs` | Modify | Add `IngestMessage::BuoyOriginAndTelemetry(BuoyOrigin, BuoyTelemetry)` and bulk poller tasks in `spawn_live_ingestors`. |
| `crates/digitalterrakey-server/src/catalog.rs` | Create | `DtkCatalogStore` with SHA-256 verified schema migrations (`dtk_catalog_migrations`), immutable `world_genesis` fail-closed public key check (`ERR_BEACON_KEY_MISMATCH`), seeded fish species/schools/ecosystems/buoys/lighthouses/sensors, and `Ed25519`-signed `SignedCatalogManifest`. |
| `crates/digitalterrakey-server/src/ring_stream.rs` | Create | `InMemoryRingSink` (bounded 60 s `PublicPulse` ring, bounded active fish school RAM map with `ACTIVE/FADING/FLATLINE`, bounded traveling fragment deltas, `existence_seq`, `elapsed_since_genesis_sec`, zero disk writes on 1 Hz ticks). |
| `crates/digitalterrakey-server/src/state.rs` | Modify | Wire `DtkCatalogStore`, `InMemoryRingSink`, `NodeMode` (`Primary` / `Relay`), `DIGITALTERRAKEY_WORLD_ID`, `DIGITALTERRAKEY_GENESIS_UNIX_SEC`, `DIGITALTERRAKEY_STORAGE_MODE` (`streaming` default vs `archive`), and `DIGITALTERRAKEY_UPSTREAM_URL`. |
| `crates/digitalterrakey-server/src/ticker.rs` | Modify | Advance `existence_seq`, handle `IngestMessage::BuoyOriginAndTelemetry`, write tick outputs to `InMemoryRingSink` (zero disk writes in default `streaming` mode; optional SQLite archive only in `archive` mode), and emit `StreamDeltaEnvelope` alongside `StreamTickMessage`. |
| `crates/digitalterrakey-server/src/routes/public.rs` & `mod.rs` | Modify | Add `GET /v1/genesis`, `GET /v1/catalog/v1`, `GET /v1/stream/snapshot`, update `ApiDoc` OpenAPI 3.1 paths, and serve `/v1/beacon/latest` + `/v1/beacon/{tick}` + `/v1/buoys` directly from `InMemoryRingSink` in streaming mode. |
| `crates/digitalterrakey-server/src/relay.rs` | Create | Open-source verifying `--mode relay` client: fetches `/v1/genesis` + `/v1/catalog/v1`, subscribes to upstream `WS /v1/stream`, strictly verifies `Ed25519` (`verify_strict`) on every tick in RAM, rejects tampered ticks, updates local `InMemoryRingSink`, and broadcasts downstream. |
| `crates/digitalterrakey-server/src/main.rs` | Modify | Support `NodeMode::Primary` vs `NodeMode::Relay` startup cleanly. |
| `scripts/verify_all.sh` | Create | Reproducible one-command verification script for release tests, clippy `-D warnings`, and all 3 WASM targets. |

---

### Task 1: Domain Contracts for `DTK_CATALOG:v1.0.0`, `DTK_STREAM:v1.0.0`, Genesis & 1st-Person Fish Delta (`digitalterrakey-domain`)

**Files:**
- Create: `crates/digitalterrakey-domain/src/catalog.rs`
- Modify: `crates/digitalterrakey-domain/src/lib.rs:1-25`
- Test: `crates/digitalterrakey-domain/src/catalog.rs` (unit tests)

**Interfaces:**
- Consumes: `crate::{ARCHITECT_VERSION, BuoyOrigin, BuoyTickState, EntropyHealth, Lighthouse, PublicPulse, TwoCharFragment, WaterType}`
- Produces:
  - Constants: `DTK_CATALOG_VERSION: &str = "DTK_CATALOG:v1.0.0"`, `DTK_STREAM_SCHEMA_VERSION: &str = "DTK_STREAM:v1.0.0"`, `DEFAULT_WORLD_ID: &str = "DTK-W01"`
  - Types: `WorldGenesis`, `WaterBodyKind` (`River`, `Lake`), `FishPulseState` (`Active`, `Fading`, `Flatline`), `FishSpeciesSpec`, `FishSchoolSpec`, `EcosystemTaxonomy`, `StreamBasinSpec`, `SensorCatalogEntry`, `CatalogPayload`, `SignedCatalogManifest`, `TravelingFragmentDelta`, `ActiveFishDelta`, `StreamDeltaPayload`, `StreamDeltaEnvelope`

- [ ] **Step 1: Write the failing unit tests in `crates/digitalterrakey-domain/src/catalog.rs` and export module**

Create `crates/digitalterrakey-domain/src/catalog.rs` with the test module first (referencing `WorldGenesis::elapsed_since_genesis`, `FishPulseState::from_idle_secs`, `DEFAULT_WORLD_ID`, `DTK_CATALOG_VERSION`, `DTK_STREAM_SCHEMA_VERSION`), and register `pub mod catalog; pub use catalog::*;` in `crates/digitalterrakey-domain/src/lib.rs`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_genesis_computes_non_negative_elapsed_seconds() {
        let g = WorldGenesis {
            world_id: DEFAULT_WORLD_ID.to_string(),
            architect_version: crate::ARCHITECT_VERSION.to_string(),
            catalog_version: DTK_CATALOG_VERSION.to_string(),
            spec_sha256: "a".repeat(64),
            genesis_unix_sec: 1_796_600_000,
            beacon_pubkey_hex: "b".repeat(64),
        };
        assert_eq!(g.elapsed_since_genesis(1_796_600_000), 0);
        assert_eq!(g.elapsed_since_genesis(1_796_603_661), 3_661);
        assert_eq!(g.elapsed_since_genesis(1_796_500_000), 0);
    }

    #[test]
    fn fish_pulse_state_transitions_active_fading_flatline() {
        assert_eq!(FishPulseState::from_idle_secs(0, 100, 300), FishPulseState::Active);
        assert_eq!(FishPulseState::from_idle_secs(99, 100, 300), FishPulseState::Active);
        assert_eq!(FishPulseState::from_idle_secs(100, 100, 300), FishPulseState::Fading);
        assert_eq!(FishPulseState::from_idle_secs(299, 100, 300), FishPulseState::Fading);
        assert_eq!(FishPulseState::from_idle_secs(300, 100, 300), FishPulseState::Flatline);
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-domain catalog::tests`
Expected: FAIL with missing types `WorldGenesis`, `FishPulseState`, etc.

- [ ] **Step 3: Implement full pure-WASM `crates/digitalterrakey-domain/src/catalog.rs`**

```rust
use crate::{BuoyOrigin, EntropyHealth, Lighthouse, PublicPulse, TwoCharFragment, WaterType};
use serde::{Deserialize, Serialize};

pub const DTK_CATALOG_VERSION: &str = "DTK_CATALOG:v1.0.0";
pub const DTK_STREAM_SCHEMA_VERSION: &str = "DTK_STREAM:v1.0.0";
pub const DEFAULT_WORLD_ID: &str = "DTK-W01";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct WorldGenesis {
    pub world_id: String,
    pub architect_version: String,
    pub catalog_version: String,
    pub spec_sha256: String,
    pub genesis_unix_sec: i64,
    pub beacon_pubkey_hex: String,
}

impl WorldGenesis {
    pub fn elapsed_since_genesis(&self, tick_unix_sec: i64) -> u64 {
        tick_unix_sec.saturating_sub(self.genesis_unix_sec).max(0) as u64
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum WaterBodyKind {
    River,
    Lake,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum FishPulseState {
    Active,
    Fading,
    Flatline,
}

impl FishPulseState {
    pub fn from_idle_secs(idle_secs: i64, fading_after_secs: i64, flatline_after_secs: i64) -> Self {
        if idle_secs >= flatline_after_secs {
            Self::Flatline
        } else if idle_secs >= fading_after_secs {
            Self::Fading
        } else {
            Self::Active
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct FishSpeciesSpec {
    pub species_id: String,
    pub display_name: String,
    pub color_hex: String,
    pub is_master_tier: bool,
    pub requires_kyc: bool,
    pub base_speed: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct FishSchoolSpec {
    pub school_id: String,
    pub region_name: String,
    pub water_type: WaterType,
    pub center_lat: f64,
    pub center_lon: f64,
    pub radius_km: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct EcosystemTaxonomy {
    pub ecosystem_id: String,
    pub name: String,
    pub water_type: WaterType,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct StreamBasinSpec {
    pub basin_id: String,
    pub display_name: String,
    pub kind: WaterBodyKind,
    pub expected_hz: f64,
    pub approx_lat: Option<f64>,
    pub approx_lon: Option<f64>,
    pub approx_country: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct SensorCatalogEntry {
    pub sensor_id: String,
    pub sensor_kind: String,
    pub label: String,
    pub lat: f64,
    pub lon: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct CatalogPayload {
    pub catalog_version: String,
    pub schema_migration_version: u32,
    pub genesis: WorldGenesis,
    pub buoys: Vec<BuoyOrigin>,
    pub lighthouses: Vec<Lighthouse>,
    pub fish_species: Vec<FishSpeciesSpec>,
    pub fish_schools: Vec<FishSchoolSpec>,
    pub ecosystems: Vec<EcosystemTaxonomy>,
    pub basins: Vec<StreamBasinSpec>,
    pub sensors: Vec<SensorCatalogEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct SignedCatalogManifest {
    pub catalog_cid_blake3: String,
    pub signature_hex: String,
    pub payload: CatalogPayload,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct TravelingFragmentDelta {
    pub source_kind: String,
    pub source_id: String,
    pub lat: f64,
    pub lon: f64,
    pub fragment: TwoCharFragment,
    pub observed_hz: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ActiveFishDelta {
    pub fish_id_short: String,
    pub species_id: String,
    pub school_id: String,
    pub is_master: bool,
    pub kyc_id_verified: bool,
    pub pulse_state: FishPulseState,
    pub lat: f64,
    pub lon: f64,
    pub last_fragment: TwoCharFragment,
    pub last_heartbeat_sec: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct StreamDeltaPayload {
    pub active_buoys_count: usize,
    pub active_basins_count: usize,
    pub active_fish_count: usize,
    pub traveling_fragments: Vec<TravelingFragmentDelta>,
    pub active_school_delta: Vec<ActiveFishDelta>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct StreamDeltaEnvelope {
    pub stream_schema: String,
    pub world_id: String,
    pub genesis_unix_sec: i64,
    pub existence_seq: u64,
    pub elapsed_since_genesis_sec: u64,
    pub health_status: EntropyHealth,
    pub pulse: PublicPulse,
    pub delta: StreamDeltaPayload,
}
```

- [ ] **Step 4: Run tests + WASM check**

Run:
```bash
export PATH="$HOME/.cargo/bin:$PATH"
cargo test -p digitalterrakey-domain
cargo check --target wasm32-unknown-unknown -p digitalterrakey-domain --no-default-features
```
Expected: All tests PASS, WASM build exits `0` with `0` warnings.

- [ ] **Step 5: Commit**

```bash
git add -- crates/digitalterrakey-domain/src/catalog.rs crates/digitalterrakey-domain/src/lib.rs
git commit -m "feat(domain): add DTK_CATALOG, WorldGenesis, and DTK_STREAM v1.0.0 contracts"
```

---

### Task 2: Bounded Dynamic Buoy Registration in `WaveEngine` (`digitalterrakey-wave`)

**Files:**
- Modify: `crates/digitalterrakey-wave/src/engine.rs:13-140`
- Test: `crates/digitalterrakey-wave/src/lib.rs`

**Interfaces:**
- Consumes: `digitalterrakey_domain::{BuoyOrigin, BuoyTelemetry, BuoyTickState}`
- Produces:
  - Constant: `pub const MAX_DYNAMIC_BUOYS: usize = 2048;`
  - Method: `WaveEngine::register_or_update_buoy(&mut self, origin: BuoyOrigin, telemetry: BuoyTelemetry) -> bool` (registers a new buoy if `self.buoys.len() < MAX_DYNAMIC_BUOYS` or updates existing buoy while preserving strict monotonic `observed_at_ms`; returns `true` if accepted, `false` if rejected due to capacity cap or stale timestamp)

- [ ] **Step 1: Write the failing tests in `crates/digitalterrakey-wave/src/lib.rs`**

```rust
#[test]
fn dynamic_buoy_registration_accepts_new_buoys_enforces_cap_and_monotonic_time() {
    let mut engine = WaveEngine::new(vec![]);
    let origin = BuoyOrigin {
        buoy_id: "NDBC-46059".into(),
        name: "Pacific 46059".into(),
        source_kind: BuoySourceKind::NoaaNdbc,
        lat: 38.05,
        lon: -129.97,
    };
    let t1 = BuoyTelemetry {
        buoy_id: "NDBC-46059".into(),
        observed_at_ms: 10_000,
        wave_height_m: Some(2.1),
        dominant_period_s: Some(11.0),
        tide_level_m: None,
        pressure_hpa: Some(1014.0),
        wind_speed_mps: Some(6.0),
        temperature_c: Some(15.2),
        raw_payload_bytes: b"sample-1".to_vec(),
    };
    assert!(engine.register_or_update_buoy(origin.clone(), t1));
    assert_eq!(engine.buoy_states().len(), 1);

    // Out-of-order stale telemetry must be rejected
    let stale = BuoyTelemetry {
        observed_at_ms: 9_000,
        ..BuoyTelemetry {
            buoy_id: "NDBC-46059".into(),
            observed_at_ms: 9_000,
            wave_height_m: Some(1.0),
            dominant_period_s: None,
            tide_level_m: None,
            pressure_hpa: None,
            wind_speed_mps: None,
            temperature_c: None,
            raw_payload_bytes: b"stale".to_vec(),
        }
    };
    assert!(!engine.register_or_update_buoy(origin, stale));
    assert_eq!(engine.buoy_states()[0].last_observed_at_ms, 10_000);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-wave dynamic_buoy_registration`
Expected: FAIL with `no method named register_or_update_buoy`.

- [ ] **Step 3: Implement `MAX_DYNAMIC_BUOYS` and `register_or_update_buoy` in `crates/digitalterrakey-wave/src/engine.rs`**

```rust
pub const MAX_DYNAMIC_BUOYS: usize = 2048;

impl WaveEngine {
    pub fn register_or_update_buoy(&mut self, origin: BuoyOrigin, telemetry: BuoyTelemetry) -> bool {
        if !self.buoys.contains_key(&origin.buoy_id) {
            if self.buoys.len() >= MAX_DYNAMIC_BUOYS {
                return false;
            }
            let init_root = compute_buoy_root(&origin.buoy_id, 0, origin.name.as_bytes());
            let frag = extract_two_char_from_digest(&init_root);
            self.buoys.insert(
                origin.buoy_id.clone(),
                BuoyTickState {
                    buoy_id: origin.buoy_id,
                    name: origin.name,
                    source_kind: origin.source_kind,
                    lat: origin.lat,
                    lon: origin.lon,
                    root_hex: hex::encode(init_root),
                    current_fragment: frag,
                    last_observed_at_ms: 0,
                },
            );
        }
        let prev_obs = self
            .buoys
            .get(&telemetry.buoy_id)
            .map(|b| b.last_observed_at_ms)
            .unwrap_or(0);
        if telemetry.observed_at_ms < prev_obs {
            return false;
        }
        self.upsert_buoy_telemetry(telemetry);
        true
    }
}
```

- [ ] **Step 4: Run tests + WASM check**

Run:
```bash
export PATH="$HOME/.cargo/bin:$PATH"
cargo test -p digitalterrakey-wave
cargo check --target wasm32-unknown-unknown -p digitalterrakey-wave
```
Expected: All tests PASS, WASM check exits `0`.

- [ ] **Step 5: Commit**

```bash
git add -- crates/digitalterrakey-wave/src/engine.rs crates/digitalterrakey-wave/src/lib.rs
git commit -m "feat(wave): support bounded dynamic global buoy registration in WaveEngine"
```

---

### Task 3: Real Global Bulk Ocean Buoy Ingestors (`digitalterrakey-ingestors`)

**Files:**
- Modify: `crates/digitalterrakey-ingestors/src/buoys.rs`
- Modify: `crates/digitalterrakey-ingestors/src/lib.rs`
- Modify: `crates/digitalterrakey-ingestors/src/tide.rs` (only if `spawn_live_ingestors` lives there — inspect exact file before edit)

**Interfaces:**
- Consumes: `digitalterrakey_domain::{BuoyOrigin, BuoySourceKind, BuoyTelemetry}`
- Produces:
  - `IngestMessage::BuoyOriginAndTelemetry(BuoyOrigin, BuoyTelemetry)`
  - `pub fn parse_ndbc_latest_obs_bulk(body: &str, observed_at_ms: i64, max_items: usize) -> Vec<(BuoyOrigin, BuoyTelemetry)>`
  - `pub async fn fetch_ndbc_latest_obs_bulk(client: &reqwest::Client, url: &str, max_items: usize) -> Result<Vec<(BuoyOrigin, BuoyTelemetry)>, String>`
  - `pub fn parse_coops_stations_bulk(json: &serde_json::Value, observed_at_ms: i64, max_items: usize) -> Vec<(BuoyOrigin, BuoyTelemetry)>`
  - `pub async fn fetch_coops_stations_bulk(client: &reqwest::Client, url: &str, max_items: usize) -> Result<Vec<(BuoyOrigin, BuoyTelemetry)>, String>`
  - `pub fn parse_usgs_all_hour_bulk(json: &serde_json::Value, observed_at_ms: i64, max_items: usize) -> Vec<(BuoyOrigin, BuoyTelemetry)>`

- [ ] **Step 1: Write failing unit & `wiremock` tests in `crates/digitalterrakey-ingestors/src/lib.rs`**

```rust
#[test]
fn bulk_ndbc_coops_and_usgs_parsers_extract_origins_and_telemetry() {
    let ndbc_bulk = "#STN LAT LON YYYY MM DD hh mm WDIR WSPD GST WVHT DPD APD MWD PRES PTDY ATMP WTMP DEWP VIS TIDE\n\
                     #text deg deg yr mo day hr mn degT m/s m/s m sec sec degT hPa hPa degC degC degC nmi ft\n\
                     14049 -12.000 65.000 2026 12 07 01 00 MM MM MM MM MM MM MM MM MM MM 29.2 MM MM MM\n\
                     46059 38.050 -129.970 2026 12 07 01 00 310 7.5 9.1 2.2 11.0 7.4 295 1015.4 MM 14.0 15.1 MM MM MM\n";
    let ndbc = parse_ndbc_latest_obs_bulk(ndbc_bulk, 1_796_600_000_000, 100);
    assert_eq!(ndbc.len(), 2);
    assert_eq!(ndbc[0].0.buoy_id, "NDBC-14049");
    assert_eq!(ndbc[0].0.lat, -12.0);
    assert_eq!(ndbc[1].1.wave_height_m, Some(2.2));
    assert_eq!(ndbc[1].1.pressure_hpa, Some(1015.4));

    let coops_json: serde_json::Value = serde_json::json!({
        "stations": [
            {"id": "1612340", "name": "Honolulu", "lat": 21.3033, "lng": -157.8645}
        ]
    });
    let coops = parse_coops_stations_bulk(&coops_json, 1_796_600_000_000, 100);
    assert_eq!(coops.len(), 1);
    assert_eq!(coops[0].0.buoy_id, "COOPS-1612340");
    assert_eq!(coops[0].0.source_kind, BuoySourceKind::NoaaCoOps);

    let usgs_json: serde_json::Value = serde_json::json!({
        "features": [{
            "id": "ci41586576",
            "properties": {"place": "4 km WSW of Anza, CA", "mag": 2.4, "time": 1_796_600_000_000_i64},
            "geometry": {"coordinates": [-116.706, 33.536, 12.1]}
        }]
    });
    let usgs = parse_usgs_all_hour_bulk(&usgs_json, 1_796_600_000_000, 50);
    assert_eq!(usgs.len(), 1);
    assert_eq!(usgs[0].0.buoy_id, "USGS-ci41586576");
    assert!((usgs[0].0.lat - 33.536).abs() < 1e-6);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-ingestors bulk_ndbc_coops_and_usgs_parsers`
Expected: FAIL with missing functions `parse_ndbc_latest_obs_bulk`, `parse_coops_stations_bulk`, `parse_usgs_all_hour_bulk`.

- [ ] **Step 3: Implement bulk parsers, async fetchers, `IngestMessage::BuoyOriginAndTelemetry`, and wire into `spawn_live_ingestors`**

Implement in `crates/digitalterrakey-ingestors/src/buoys.rs` with strict coordinate bounds (`lat` in `-90.0..=90.0`, `lon` in `-180.0..=180.0`, finite check), `max_items` cap, sentinel filtering (`MM`, `999`, `99.00`), and wire periodic 5-min NDBC bulk (`https://www.ndbc.noaa.gov/data/latest_obs/latest_obs.txt`), 6-min CO-OPS station bulk (`https://api.tidesandcurrents.noaa.gov/mdapi/prod/webapi/stations.json?type=waterlevels`), and 60-s USGS seismic bulk (`https://earthquake.usgs.gov/earthquakes/feed/v1.0/summary/all_hour.geojson`) protected by `CircuitBreaker`.

- [ ] **Step 4: Run tests + clippy**

Run:
```bash
export PATH="$HOME/.cargo/bin:$PATH"
cargo test -p digitalterrakey-ingestors
cargo clippy -p digitalterrakey-ingestors --all-targets -- -D warnings
```
Expected: All tests PASS, 0 clippy warnings.

- [ ] **Step 5: Commit**

```bash
git add -- crates/digitalterrakey-ingestors/src/buoys.rs crates/digitalterrakey-ingestors/src/lib.rs crates/digitalterrakey-ingestors/src/tide.rs
git commit -m "feat(ingestors): add bulk NOAA NDBC, CO-OPS, and USGS global buoy ingestors"
```

---

### Task 4: Signed Structural Catalog (`DtkCatalogStore` — `< 5 MB` + Migrations + Fail-Closed `world_genesis`)

**Files:**
- Modify: `crates/digitalterrakey-crypto/src/beacon.rs` (add `BeaconSigner::sign_catalog_bytes` + `pub fn verify_catalog_bytes` using `BLAKE3` + `Ed25519 verify_strict`)
- Create: `crates/digitalterrakey-server/src/catalog.rs`
- Modify: `crates/digitalterrakey-server/src/lib.rs` (export `pub mod catalog;`)
- Test: `crates/digitalterrakey-server/src/catalog.rs` (unit tests for migrations, checksum mismatch rejection, fail-closed `ERR_BEACON_KEY_MISMATCH`, and `SignedCatalogManifest` verification)

**Interfaces:**
- Consumes: `digitalterrakey_domain::{CatalogPayload, SignedCatalogManifest, WorldGenesis, ...}`, `digitalterrakey_crypto::BeaconSigner`
- Produces:
  - `CatalogError` (`Sqlite`, `MigrationChecksumMismatch`, `BeaconKeyMismatch`, `InvalidSignature`)
  - `DtkCatalogStore::open_and_migrate(path: &str, world_id: &str, genesis_unix_sec: i64, signer: &BeaconSigner) -> Result<Self, CatalogError>`
  - `DtkCatalogStore::genesis(&self) -> Result<WorldGenesis, CatalogError>`
  - `DtkCatalogStore::upsert_buoy_origin(&self, b: &BuoyOrigin) -> Result<(), CatalogError>`
  - `DtkCatalogStore::export_signed_manifest(&self, signer: &BeaconSigner) -> Result<SignedCatalogManifest, CatalogError>`
  - `pub fn verify_signed_catalog(manifest: &SignedCatalogManifest, expected_pubkey_hex: &str) -> Result<(), CatalogError>`

- [ ] **Step 1: Write failing unit tests in `crates/digitalterrakey-server/src/catalog.rs`**

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use digitalterrakey_crypto::BeaconSigner;

    #[test]
    fn catalog_migrates_verifies_signed_manifest_and_enforces_genesis_key() {
        let dir = std::env::temp_dir().join(format!("dtk-cat-{}.db", uuid::Uuid::new_v4()));
        let path = dir.to_string_lossy().to_string();
        let signer_a = BeaconSigner::from_seed([11u8; 32]);
        let signer_b = BeaconSigner::from_seed([22u8; 32]);

        let store = DtkCatalogStore::open_and_migrate(&path, "DTK-W01", 1_796_600_000, &signer_a)
            .expect("open and migrate v1 catalog");
        let manifest = store.export_signed_manifest(&signer_a).expect("export signed manifest");
        assert_eq!(manifest.payload.genesis.world_id, "DTK-W01");
        assert!(!manifest.payload.fish_species.is_empty());
        assert!(!manifest.payload.fish_schools.is_empty());
        assert!(verify_signed_catalog(&manifest, &signer_a.public_key_hex()).is_ok());

        // Tampering any field must fail Ed25519/BLAKE3 verification
        let mut tampered = manifest.clone();
        tampered.payload.genesis.world_id = "DTK-W99".into();
        assert!(verify_signed_catalog(&tampered, &signer_a.public_key_hex()).is_err());

        drop(store);

        // Reopening with a DIFFERENT beacon seed MUST fail closed (ERR_BEACON_KEY_MISMATCH)
        let err = DtkCatalogStore::open_and_migrate(&path, "DTK-W01", 1_796_600_000, &signer_b);
        assert!(matches!(err, Err(CatalogError::BeaconKeyMismatch { .. })));

        // Reopening with original seed MUST succeed idempotently
        assert!(DtkCatalogStore::open_and_migrate(&path, "DTK-W01", 1_796_600_000, &signer_a).is_ok());
        let _ = std::fs::remove_file(&dir);
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-server catalog::tests`
Expected: FAIL because `catalog` module does not exist yet.

- [ ] **Step 3: Implement `crates/digitalterrakey-server/src/catalog.rs`**

Implement:
- `dtk_catalog_migrations (version INTEGER PRIMARY KEY, name TEXT NOT NULL, sha256 TEXT NOT NULL, applied_at_ms INTEGER NOT NULL)` running embedded migrations `0001_structural_catalog_v1` inside explicit SQLite transactions and failing closed if an applied migration's SHA-256 differs.
- The 7 structural tables (`world_genesis`, `catalog_buoys`, `catalog_lighthouses`, `taxonomy_ecosystems`, `taxonomy_fish_species`, `taxonomy_schools`, `catalog_basins`, `catalog_sensors`, `catalog_access_control`) seeded with default global buoys, 6 UN/LOCODE lighthouses, 4 fish species (`anonymous_digital`, `facecheck_standard`, `facecheck_kyc_verified`, `facecheck_master`), 6 global ocean fish schools, 3 ecosystem water types, default `river:public-global` basin, and default Ping sensors.
- Immutable `world_genesis` check on startup: insert on first boot; on every subsequent boot verify `stored.beacon_pubkey_hex == signer.public_key_hex()` and `stored.world_id == world_id` else return `CatalogError::BeaconKeyMismatch`.
- `export_signed_manifest` & `verify_signed_catalog` hashing canonical JSON with `BLAKE3` (`DIGITALTERRAKEY:ARCH:v1:CATALOG_MANIFEST`) and signing/verifying with `Ed25519` (`verify_strict`).

- [ ] **Step 4: Run tests + clippy**

Run:
```bash
export PATH="$HOME/.cargo/bin:$PATH"
cargo test -p digitalterrakey-server catalog::tests
cargo clippy -p digitalterrakey-server --all-targets -- -D warnings
```
Expected: PASS, 0 warnings.

- [ ] **Step 5: Commit**

```bash
git add -- crates/digitalterrakey-server/src/catalog.rs crates/digitalterrakey-server/src/lib.rs
git commit -m "feat(server): add versioned signed structural catalog and fail-closed world genesis"
```

---

### Task 5: Zero-DB Real-Time `InMemoryRingSink`, `existence_seq`, `Día 0` Clock & Stream Endpoints (`digitalterrakey-server`)

**Files:**
- Create: `crates/digitalterrakey-server/src/ring_stream.rs`
- Modify: `crates/digitalterrakey-server/src/state.rs`
- Modify: `crates/digitalterrakey-server/src/ticker.rs`
- Modify: `crates/digitalterrakey-server/src/routes/public.rs`
- Modify: `crates/digitalterrakey-server/src/routes/mod.rs`
- Modify: `crates/digitalterrakey-server/src/lib.rs`
- Test: `crates/digitalterrakey-server/tests/api_integration.rs`

**Interfaces:**
- Consumes: `crate::catalog::DtkCatalogStore`, `digitalterrakey_domain::{StreamDeltaEnvelope, WorldGenesis, PublicPulse, BuoyTickState, ActiveFishDelta, FishPulseState}`
- Produces:
  - `InMemoryRingSink`: bounded 60 s `VecDeque<(PublicPulse, Vec<BuoyTickState>)>`, active fish RAM map (`MAX_ACTIVE_FISH_RAM = 2048`), `existence_seq: u64`, `record_tick(...) -> StreamDeltaEnvelope`, `latest_pulse()`, `pulse_by_tick(tick)`, `buoys_for_tick(tick)`, `snapshot_delta()`
  - `AppConfig` fields: `world_id: String`, `genesis_unix_sec: i64`, `catalog_path: String`, `archive_pulses_to_sqlite: bool` (defaults to `false` in `from_env()` for zero-DB streaming; tests that audit SQLite explicitly toggle or inspect both!)
  - New OpenAPI 3.1 endpoints:
    - `GET /v1/genesis` → `WorldGenesis` + current `existence_seq` + `elapsed_since_genesis_sec`
    - `GET /v1/catalog/v1` → `SignedCatalogManifest`
    - `GET /v1/stream/snapshot` → latest `StreamDeltaEnvelope`

- [ ] **Step 1: Write failing tests in `crates/digitalterrakey-server/src/ring_stream.rs` and `tests/api_integration.rs`**

```rust
#[test]
fn ring_sink_bounds_to_sixty_ticks_tracks_existence_seq_and_fish_lifecycle() {
    let genesis = WorldGenesis {
        world_id: "DTK-W01".into(),
        architect_version: ARCHITECT_VERSION.into(),
        catalog_version: DTK_CATALOG_VERSION.into(),
        spec_sha256: "a".repeat(64),
        genesis_unix_sec: 1_000,
        beacon_pubkey_hex: "b".repeat(64),
    };
    let mut ring = InMemoryRingSink::new(genesis);
    let signer = BeaconSigner::from_seed([5u8; 32]);
    for i in 0..75_i64 {
        let p = signer.sign_pulse(1_000 + i, [0u8; 32], [1u8; 32], [2u8; 32], EntropyHealth::Healthy, 0, 0, 0);
        let env = ring.record_tick(p, vec![], vec![]);
        assert_eq!(env.existence_seq, i as u64);
        assert_eq!(env.elapsed_since_genesis_sec, i as u64);
    }
    assert_eq!(ring.retained_pulse_count(), 60);
    assert_eq!(ring.latest_pulse().unwrap().tick_unix_sec, 1_074);
    assert!(ring.pulse_by_tick(1_000).is_none());
    assert!(ring.pulse_by_tick(1_074).is_some());
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-server ring_stream::tests`
Expected: FAIL because `ring_stream` does not exist yet.

- [ ] **Step 3: Implement `ring_stream.rs`, wire into `AppState`, `ticker.rs`, and expose `/v1/genesis`, `/v1/catalog/v1`, `/v1/stream/snapshot`**

Key invariants:
- `AppState` holds `pub catalog: Arc<Mutex<DtkCatalogStore>>` and `pub ring: Arc<tokio::sync::RwLock<InMemoryRingSink>>` (non-blocking concurrent reads for HTTP/WS!).
- In `ticker.rs`: `IngestMessage::BuoyOriginAndTelemetry(origin, telemetry)` registers the buoy dynamically into `WaveEngine::register_or_update_buoy`; every 1 Hz tick writes to `state.ring.write().await.record_tick(...)` (**0 disk writes** in default streaming mode `archive_pulses_to_sqlite == false`; preserves full SQLite write path when `archive_pulses_to_sqlite == true` so existing archival tests pass cleanly!).
- `GET /v1/beacon/latest`, `GET /v1/beacon/{tick}`, and `GET /v1/beacon/{tick}/proof/{buoy_id}` read from `state.ring` first (sub-millisecond lock-free-style read!) and fall back to optional archive store only if present.
- Register all 3 new routes in `ApiDoc` (`utoipa`) and update `openapi_spec_exposes_all_documented_paths` in `tests/api_integration.rs`.

- [ ] **Step 4: Run full workspace tests + clippy**

Run:
```bash
export PATH="$HOME/.cargo/bin:$PATH"
cargo test --workspace --release
cargo clippy --workspace --all-targets -- -D warnings
```
Expected: ALL tests PASS (52+ existing + new tests), 0 warnings.

- [ ] **Step 5: Commit**

```bash
git add -- crates/digitalterrakey-server/src/ring_stream.rs crates/digitalterrakey-server/src/state.rs crates/digitalterrakey-server/src/ticker.rs crates/digitalterrakey-server/src/routes/public.rs crates/digitalterrakey-server/src/routes/mod.rs crates/digitalterrakey-server/src/lib.rs crates/digitalterrakey-server/tests/api_integration.rs
git commit -m "feat(server): add zero-DB InMemoryRingSink, WorldGenesis clock, and catalog endpoints"
```

---

### Task 6: Open-Source Verifying `--mode relay` Node & Reproducible `scripts/verify_all.sh`

**Files:**
- Modify: `Cargo.toml` (add `tokio-tungstenite = "0.26"` and `futures-util = "0.3"` to `[workspace.dependencies]`)
- Modify: `crates/digitalterrakey-server/Cargo.toml` (add `reqwest`, `tokio-tungstenite`, `futures-util`)
- Create: `crates/digitalterrakey-server/src/relay.rs`
- Modify: `crates/digitalterrakey-server/src/main.rs` & `crates/digitalterrakey-server/src/lib.rs`
- Create: `scripts/verify_all.sh`
- Test: `crates/digitalterrakey-server/tests/api_integration.rs` (E2E live primary → verifying relay test, including rejection of a 1-byte tampered pulse)

**Interfaces:**
- Consumes: `digitalterrakey_crypto::verify_public_pulse`, `crate::catalog::verify_signed_catalog`, `crate::ring_stream::InMemoryRingSink`
- Produces:
  - `pub fn verify_and_ingest_relay_tick(expected_pubkey_hex: &str, msg: StreamTickMessage, ring: &mut InMemoryRingSink) -> Result<StreamDeltaEnvelope, String>`
  - `pub fn spawn_relay_loop(state: Arc<AppState>, upstream_http_base: String) -> tokio::task::JoinHandle<()>`
  - Env vars: `DIGITALTERRAKEY_NODE_MODE=primary|relay`, `DIGITALTERRAKEY_UPSTREAM_URL=http://...`

- [ ] **Step 1: Write failing unit & E2E tests for relay verification and tamper rejection**

```rust
#[test]
fn relay_accepts_valid_signed_tick_and_rejects_tampered_tick() {
    let signer = BeaconSigner::from_seed([33u8; 32]);
    let pubkey = signer.public_key_hex();
    let genesis = WorldGenesis {
        world_id: "DTK-W01".into(),
        architect_version: ARCHITECT_VERSION.into(),
        catalog_version: DTK_CATALOG_VERSION.into(),
        spec_sha256: architect_v1_spec_sha256_hex(),
        genesis_unix_sec: 2_000,
        beacon_pubkey_hex: pubkey.clone(),
    };
    let mut ring = InMemoryRingSink::new(genesis);
    let pulse = signer.sign_pulse(2_001, [0u8; 32], [1u8; 32], [2u8; 32], EntropyHealth::Healthy, 1, 0, 0);
    let valid_msg = StreamTickMessage {
        pulse: pulse.clone(),
        buoys: vec![],
        active_waves: vec![],
        bio_events: vec![],
        maritime_events: vec![],
        kraken_alerts: vec![],
    };
    assert!(verify_and_ingest_relay_tick(&pubkey, valid_msg, &mut ring).is_ok());
    assert_eq!(ring.retained_pulse_count(), 1);

    // Tamper 1 character of pulse_hash -> relay MUST reject
    let mut bad_pulse = pulse;
    bad_pulse.pulse_hash.replace_range(0..1, if bad_pulse.pulse_hash.starts_with('0') { "1" } else { "0" });
    let tampered_msg = StreamTickMessage {
        pulse: bad_pulse,
        buoys: vec![],
        active_waves: vec![],
        bio_events: vec![],
        maritime_events: vec![],
        kraken_alerts: vec![],
    };
    assert!(verify_and_ingest_relay_tick(&pubkey, tampered_msg, &mut ring).is_err());
    assert_eq!(ring.retained_pulse_count(), 1);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `export PATH="$HOME/.cargo/bin:$PATH" && cargo test -p digitalterrakey-server relay::tests`
Expected: FAIL because `relay` module does not exist yet.

- [ ] **Step 3: Implement `crates/digitalterrakey-server/src/relay.rs`, wire `NodeMode::Relay` in `main.rs`, and create `scripts/verify_all.sh`**

Implement:
- `verify_and_ingest_relay_tick`: runs `verify_public_pulse(&msg.pulse, expected_pubkey_hex)` (strict Ed25519), rejects invalid signatures without mutating RAM, updates `InMemoryRingSink` and returns verified `StreamDeltaEnvelope`.
- `spawn_relay_loop`: fetches `/v1/catalog/v1` and verifies `verify_signed_catalog` against `/v1/genesis`, connects to `ws(s)://<upstream>/v1/stream` via `tokio-tungstenite` with exponential reconnect backoff (`1s..30s`), verifies every incoming `StreamTickMessage` in RAM, updates `state.ring`, and re-broadcasts on `state.stream_tx`.
- `scripts/verify_all.sh` (`chmod +x`): runs release workspace tests, clippy `-D warnings`, and all 3 `wasm32-unknown-unknown` target checks.

- [ ] **Step 4: Run `./scripts/verify_all.sh`**

Run: `./scripts/verify_all.sh`
Expected: Exit `0`, all workspace tests PASS (including primary → relay E2E and zero-retention audit), 0 clippy warnings, all 3 WASM crates clean.

- [ ] **Step 5: Commit**

```bash
git add -- Cargo.toml Cargo.lock crates/digitalterrakey-server/Cargo.toml crates/digitalterrakey-server/src/relay.rs crates/digitalterrakey-server/src/main.rs crates/digitalterrakey-server/src/lib.rs crates/digitalterrakey-server/tests/api_integration.rs scripts/verify_all.sh
git commit -m "feat(server): add zero-DB verifying relay mode and reproducible verify_all script"
```
