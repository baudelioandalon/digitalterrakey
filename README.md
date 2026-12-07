<p align="center">
  <a href="https://digitalterrakey.com">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="web/logo.svg" />
      <source media="(prefers-color-scheme: light)" srcset="web/logo-mono-dark.svg" />
      <img src="web/logo.svg" alt="DigitalTerraKey Official Emblem" width="128" height="128" />
    </picture>
  </a>
</p>

# DigitalTerraKey Core (`ARCHITECT:v1.0.0`)

**Website:** [https://digitalterrakey.com](https://digitalterrakey.com) · **Contact:** [hello@digitalterrakey.com](mailto:hello@digitalterrakey.com) · **Security:** [security@digitalterrakey.com](mailto:security@digitalterrakey.com) · **Repository:** [https://github.com/baudelioandalon/digitalterrakey](https://github.com/baudelioandalon/digitalterrakey) · **License:** [Apache-2.0](LICENSE)

**DigitalTerraKey** is a cyber-physical cryptographic entropy engine, live geospatial internet-mapping platform, defensive telemetry hub, and real-time Data-as-a-Service (`DaaS`) backend written in **Rust** with **WebAssembly (`wasm32-unknown-unknown`)** core crates.

Every `1 Hz` tick, DigitalTerraKey fuses uncontrollable real-world physical telemetry (oceanographic buoys, coastal tide gauges, meteorological & seismic anchors, maritime AIS ports) with live digital signals (global news/media tides, latency currents, defensive honeypots, and zero-PII HMAC-pseudonymized FaceCheck heartbeats) into a signed `Ed25519` public beacon (`PublicPulse`) backed by `BLAKE3` Merkle inclusion proofs.

---

## Cyber-Physical Architecture

```
Physical & Real-World Layer
  ├── Buoys          (NOAA NDBC, NOAA CO-OPS, Open-Meteo, USGS Seismic)
  ├── Lighthouses    (UN/LOCODE Ports, Digitraffic Marine AIS, non-PII arrivals)
  ├── FaceCheck      (HMAC-pseudonymized Fish: birth, heartbeat, consume)
  └── Probing        (Ed25519-signed business discovery & physical_only radar)
        │
        ▼
Digital & Security Layer
  ├── Digital Tide   (live GDELT poller, ready extensible Wikimedia SSE & RSS/Atom parsers, geographic account events)
  ├── Ping Currents  (HTTP latency probes -> submarine currents / tide height)
  └── Honeypots      (Defensive decoy sensors & Kraken outage alerts)
        │
        ▼
DigitalTerraKey Core (Rust Workspace + WASM)
  ├── digitalterrakey-domain     Pure domain contracts, ARCHITECT:v1.0.0, SecurityTier T1..T4
  ├── digitalterrakey-crypto     2-char extractor, BLAKE3 Merkle, Ed25519, Argon2id/HKDF, BIP-39/32/SLIP-0010
  ├── digitalterrakey-wave       64-bit Quadkey (z=0..30), 1 Hz Haversine wave engine, fail-closed health
  ├── digitalterrakey-ingestors  Circuit-broken connectors & anti-replay HMAC-SHA256 FaceCheck verifier
  └── digitalterrakey-server     Axum REST (OpenAPI 3.1), WS /v1/stream (1 Hz), SQLite WAL (14 public tables)
```

### Zoom-Scaled Security Tiers

| Tier | Zoom Range | Output Width | Key Derivation |
|---|---|---|---|
| `T1Orbit` | `0.0 <= z < 7.0` | 128-bit | `HKDF-SHA3` |
| `T2Coastal` | `7.0 <= z < 14.0` | 256-bit | `HKDF-SHA3` |
| `T3Reef` | `14.0 <= z < 20.0` | 384-bit | `Argon2id` + `HKDF-SHA3` |
| `T4FaceToFace` | `20.0 <= z <= 30.0` | 512-bit | `Argon2id` + `HKDF-SHA3` |

Supported output formats: `raw_seed`, `bip39`, `ed25519` (`SLIP-0010`), `secp256k1` (`BIP-32`), `x25519`, and `symmetric_aead`.

---

## Workspace Crates

| Crate | Purpose | `wasm32-unknown-unknown` |
|---|---|---|
| [`crates/digitalterrakey-domain`](crates/digitalterrakey-domain) | Pure types, `ARCHITECT:v1.0.0` manifest, `SecurityTier`, strict zero-PII models | Yes (`--no-default-features`) |
| [`crates/digitalterrakey-crypto`](crates/digitalterrakey-crypto) | `BLAKE3` Merkle proofs, `Ed25519` signing, `Argon2id`/`HKDF`, HD wallets, `ZeroizeOnDrop` | Yes |
| [`crates/digitalterrakey-wave`](crates/digitalterrakey-wave) | `u64` Quadkey (`z=0..=30`), Haversine 1 Hz wave field, 60 s buffer, health monitor | Yes |
| [`crates/digitalterrakey-ingestors`](crates/digitalterrakey-ingestors) | Live pollers (`NOAA NDBC`/`CO-OPS`, `Open-Meteo`, `USGS`, `GDELT`, `Digitraffic AIS`, `HTTP Ping`) with circuit breakers, ready extensible `Wikimedia SSE` & `RSS/Atom` parsers, and FaceCheck HMAC-SHA256 anti-replay | Native |
| [`crates/digitalterrakey-server`](crates/digitalterrakey-server) | Axum REST + `WS /v1/stream` server, SQLite WAL storage, OpenAPI 3.1 spec | Native |

---

## Quickstart

### Prerequisites

- Rust stable toolchain (`rustup target add wasm32-unknown-unknown`)

### Run the Server

```bash
# Optional configuration environment variables:
export DIGITALTERRAKEY_BIND="127.0.0.1:8080"
export DIGITALTERRAKEY_DB_PATH="digitalterrakey_public.db"
export DIGITALTERRAKEY_API_KEYS="dev-secret-api-key"
export DIGITALTERRAKEY_ENABLE_LIVE_INGESTORS="false" # set true for live external feeds

cargo run -p digitalterrakey-server
```

Available environment variables:
- `DIGITALTERRAKEY_BIND` — Listen address (default: `0.0.0.0:8080`)
- `DIGITALTERRAKEY_DB_PATH` — SQLite WAL path (default: `digitalterrakey_public.db`)
- `DIGITALTERRAKEY_BEACON_SEED_HEX` — Optional 64-hex-char (32-byte) Ed25519 beacon seed (defaults to `OsRng`)
- `DIGITALTERRAKEY_API_KEYS` — Comma-separated raw keys or 64-char SHA-256 hex hashes for `x-api-key`
- `DIGITALTERRAKEY_ADMIN_KEY` — Dedicated admin key (raw or 64-char SHA-256 hex) required for `POST /v1/data/api-keys` (falls back to `DIGITALTERRAKEY_API_KEYS` only when unset)
- `DIGITALTERRAKEY_ALLOW_ANONYMOUS_DERIVE` — `true`/`1` to allow anonymous calls to `POST /v1/keys/derive` only (does not bypass other privileged endpoints; default: `false`)
- `DIGITALTERRAKEY_FACECHECK_SECRETS` — Comma-separated `issuer_id:secret` pairs for FaceCheck HMAC verification
- `DIGITALTERRAKEY_ENABLE_LIVE_INGESTORS` — `false`/`0` to disable outbound network ingestors (default: `true`)

### Core Endpoints & Live Stream

- `GET /.well-known/digitalterrakey.json` — Discovery manifest, `ARCHITECT:v1.0.0`, and Ed25519 beacon public key
- `GET /v1/openapi.json` — Full **OpenAPI 3.1** JSON specification
- `GET /v1/architect/versions` — Immutable architect version manifests & `spec_sha256`
- `GET /v1/health` — Current `EntropyHealth` (`healthy`, `degraded`, `halted`) and last tick
- `GET /v1/beacon/latest` & `GET /v1/beacon/{tick}` — Signed `PublicPulse`
- `GET /v1/beacon/{tick}/proof/{buoy_id}` — `BLAKE3` Merkle inclusion proof for any buoy
- `GET /v1/buoys` & `GET /v1/lighthouses` — Physical anchors and UN/LOCODE maritime ports
- `POST /v1/lighthouses/{lighthouse_id}/dock` & `GET /v1/lighthouses/{lighthouse_id}/arrivals` — Authenticated maritime/customs vessel arrival drop ingestion and arrival history
- `POST /v1/accounts/events` — Authenticated geographic camera/stream event ingestion (`x-account-key`)
- `POST /v1/ingest/facecheck/pulse` — Signed zero-PII FaceCheck bio-heartbeat webhook (`HMAC-SHA256` with anti-replay)
- `GET /v1/fish/{fish_id}/snapshots` & `GET /v1/fish/{fish_id}/profile` — Pseudonymized FaceCheck snapshots (`kyc_id_verified` filter, absorption & diet stats)
- `POST /v1/probe/scan` — Topological probing with `Ed25519`-signed discovery records
- `POST /v1/forge/session`, `POST /v1/forge/{id}/pick`, `POST /v1/forge/{id}/finalize` — Interactive 1-digit/sec stealth key forge
- `POST /v1/keys/derive` — Programmatic zoom-tiered key derivation (fail-closed `503` when `EntropyHealth::Halted`)
- `POST /v1/threat/honeypot`, `POST /v1/threat/kraken/simulate`, `GET /v1/threat/alerts` — Defensive alerts (simulations marked `is_simulation: true`)
- `GET /v1/ping/currents`, `GET /v1/insights/heatmap`, `GET /v1/insights/top-places`, `POST /v1/data/api-keys` — Commercial DaaS & scoped API key issuance
- `GET /v1/reefs` — Mapped digital ecosystems (`saltwater`, `freshwater`, `estuary`) and `physical_only` niches
- `GET /v1/stream` (`WS /v1/stream`) — Real-time `1 Hz` WebSocket broadcast of `StreamTickMessage`

---

## Verification & WASM Compilation

```bash
# Run full workspace test suite in release mode (includes zero-retention SQLite audit)
cargo test --workspace --release

# Lint all crates and targets with warnings denied
cargo clippy --workspace --all-targets -- -D warnings

# Cross-compile pure core crates to WebAssembly
cargo check --target wasm32-unknown-unknown -p digitalterrakey-domain --no-default-features
cargo check --target wasm32-unknown-unknown -p digitalterrakey-crypto
cargo check --target wasm32-unknown-unknown -p digitalterrakey-wave
```

---

## Zero-Retention & Privacy Guarantees (LFPDPPP / GDPR)

1. **Zero Secret Persistence:** Private keys, seeds, mnemonics, `client_commitment_hex` values, and user `(lat, lon, zoom)` coordinates are never written to SQLite, disk, or logs. Temporary in-memory forge buffers implement `ZeroizeOnDrop` and are evicted immediately upon finalization.
2. **Hashed API Credentials:** Commercial DaaS API keys (`dtk_live_...`) are returned once on creation and persisted solely as `SHA-256` hashes, verified in constant time.
3. **Fail-Closed Entropy Gate:** If `EntropyHealth` degrades to `Halted`, `/v1/keys/derive` and `/v1/forge/{id}/finalize` reject derivation requests with `503 Service Unavailable` (`ENTROPY_HALTED`).
4. **Zero-PII FaceCheck Ingestion:** `FaceCheckPulse` enforces `#[serde(deny_unknown_fields)]` and HMAC-SHA256 anti-replay validation—rejecting names, biometric templates, national ID/INE numbers, or confidential customs records at deserialization time.
5. **Automated Audit Proof:** `crates/digitalterrakey-server/tests/zero_retention_audit.rs` exercises all four `SecurityTier`s (`T1..T4`), interactive forge sessions, and API key issuance with sentinel inputs, then dumps all 14 SQLite tables to prove zero leakage.

---

## 4-Phase Roadmap

1. **Phase 1 — DigitalTerraKey Core (`ARCHITECT:v1.0.0`)** *(Implemented)*: Rust + WASM cryptographic core, 1 Hz wave engine, cyber-physical ingestors, OpenAPI 3.1 / WS server, and zero-retention SQLite audit.
2. **Phase 2 — La Superficie (`ARCHITECT:v2.0.0`)**: Figma-first live world map UI, WASM local stealth key forge (`z=0..30`), DaaS console, and interactive proof verifier.
3. **Phase 3 — Las Profundidades & Probing Game (`ARCHITECT:v3.0.0`)**: Figma-first 3D underwater Matrix explorer (WebGL / Three.js), respectful topological internet crawler, `physical_only` B2B niche radar, and live probing gameplay.
4. **Phase 4 — DigitalTerraKey Coin (`ARCHITECT:v4.0.0`)**: Consensus & ledger anchored on signed `PublicPulse` epochs and `BLAKE3` Merkle proofs, anti-Sybil `kyc_id_verified` attestations (zero-PII), and HD wallets built on `digitalterrakey-crypto`.

---

## License

Licensed under the [Apache License, Version 2.0](LICENSE).
