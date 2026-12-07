use crate::catalog::verify_signed_catalog;
use crate::ring_stream::{InMemoryRingSink, MAX_RING_PULSES};
use crate::routes::public::GenesisStatusResponse;
use crate::state::AppState;
use digitalterrakey_crypto::{verify_public_pulse, BasinMerkleTree, BuoyMerkleTree};
use digitalterrakey_domain::{
    PublicPulse, SignedCatalogManifest, StreamDeltaEnvelope, StreamTickMessage, WorldGenesis,
};
use futures_util::StreamExt;
use std::sync::Arc;
use std::time::Duration;
use tokio::task::JoinHandle;
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;

const MAX_RECONNECT_BACKOFF_SECS: u64 = 30;
const WS_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const WS_READ_TIMEOUT: Duration = Duration::from_secs(30);

/// Verifies a signed upstream [`StreamTickMessage`] with strict Ed25519 signature checks,
/// specification compatibility, monotonic tick progression, and `prev_pulse_hash` chaining
/// before mutating [`InMemoryRingSink`].
pub fn verify_and_ingest_relay_tick(
    expected_pubkey_hex: &str,
    msg: StreamTickMessage,
    ring: &mut InMemoryRingSink,
) -> Result<StreamDeltaEnvelope, String> {
    verify_public_pulse(&msg.pulse, expected_pubkey_hex)
        .map_err(|e| format!("invalid pulse signature: {e}"))?;

    if msg.pulse.architect_version != ring.genesis().architect_version {
        return Err(format!(
            "architect_version mismatch: expected {}, got {}",
            ring.genesis().architect_version,
            msg.pulse.architect_version
        ));
    }
    if msg.pulse.spec_sha256 != ring.genesis().spec_sha256 {
        return Err(format!(
            "spec_sha256 mismatch: expected {}, got {}",
            ring.genesis().spec_sha256,
            msg.pulse.spec_sha256
        ));
    }

    if let Some(prev) = ring.latest_pulse() {
        if msg.pulse.tick_unix_sec <= prev.tick_unix_sec {
            return Err(format!(
                "non-monotonic relay tick: incoming {} <= previous {}",
                msg.pulse.tick_unix_sec, prev.tick_unix_sec
            ));
        }
        if msg.pulse.prev_pulse_hash != prev.pulse_hash {
            return Err(format!(
                "prev_pulse_hash chain mismatch at tick {}: expected {}, got {}",
                msg.pulse.tick_unix_sec, prev.pulse_hash, msg.pulse.prev_pulse_hash
            ));
        }
    }

    let computed_basins_root = hex::encode(BasinMerkleTree::from_basin_states(&msg.basins).root());
    if (!msg.basins.is_empty() || !msg.basins_merkle_root.is_empty())
        && computed_basins_root != msg.basins_merkle_root
    {
        return Err(format!(
            "basins merkle root mismatch at tick {}: frame={}, computed={}",
            msg.pulse.tick_unix_sec, msg.basins_merkle_root, computed_basins_root
        ));
    }

    Ok(ring.record_tick_with_basins(
        msg.pulse,
        msg.buoys,
        msg.bio_events,
        msg.basins,
        computed_basins_root,
    ))
}

/// Converts an upstream HTTP(S) base URL into its `ws(s)://.../v1/stream` WebSocket endpoint.
pub fn derive_ws_stream_url(upstream_http_base: &str) -> Result<String, String> {
    let trimmed = upstream_http_base.trim().trim_end_matches('/');
    let ws_base = if let Some(rest) = trimmed.strip_prefix("https://") {
        format!("wss://{rest}")
    } else if let Some(rest) = trimmed.strip_prefix("http://") {
        format!("ws://{rest}")
    } else {
        return Err(format!(
            "upstream URL must start with http:// or https://, got '{upstream_http_base}'"
        ));
    };

    let after_scheme = ws_base
        .split_once("://")
        .map(|(_, after)| after)
        .unwrap_or("");
    if after_scheme.is_empty() || after_scheme.starts_with('/') {
        return Err(format!(
            "upstream URL is missing host: '{upstream_http_base}'"
        ));
    }

    Ok(format!("{ws_base}/v1/stream"))
}

async fn fetch_and_verify_upstream_metadata(
    state: &AppState,
    client: &reqwest::Client,
    upstream_base: &str,
) -> Result<(WorldGenesis, SignedCatalogManifest), String> {
    let genesis_url = format!("{upstream_base}/v1/genesis");
    let genesis_resp: GenesisStatusResponse = client
        .get(&genesis_url)
        .send()
        .await
        .map_err(|e| format!("GET {genesis_url} failed: {e}"))?
        .error_for_status()
        .map_err(|e| format!("GET {genesis_url} HTTP error: {e}"))?
        .json()
        .await
        .map_err(|e| format!("decode {genesis_url} JSON failed: {e}"))?;

    let genesis = genesis_resp.genesis;
    if let Some(expected_pin) = state.config.expected_beacon_pubkey_hex.as_deref() {
        if !genesis.beacon_pubkey_hex.eq_ignore_ascii_case(expected_pin) {
            return Err(format!(
                "ERR_BEACON_KEY_MISMATCH: expected pinned pubkey {expected_pin}, upstream returned {}",
                genesis.beacon_pubkey_hex
            ));
        }
    }
    if let Some(prev_manifest) = state.upstream_catalog.read().await.as_ref() {
        if genesis != prev_manifest.payload.genesis {
            return Err(format!(
                "ERR_BEACON_KEY_MISMATCH: upstream genesis changed after initial pin (expected world={} pubkey={}, got world={} pubkey={})",
                prev_manifest.payload.genesis.world_id,
                prev_manifest.payload.genesis.beacon_pubkey_hex,
                genesis.world_id,
                genesis.beacon_pubkey_hex,
            ));
        }
    }

    let catalog_url = format!("{upstream_base}/v1/catalog/v1");
    let manifest: SignedCatalogManifest = client
        .get(&catalog_url)
        .send()
        .await
        .map_err(|e| format!("GET {catalog_url} failed: {e}"))?
        .error_for_status()
        .map_err(|e| format!("GET {catalog_url} HTTP error: {e}"))?
        .json()
        .await
        .map_err(|e| format!("decode {catalog_url} JSON failed: {e}"))?;

    verify_signed_catalog(&manifest, &genesis.beacon_pubkey_hex)
        .map_err(|e| format!("upstream catalog verification failed: {e}"))?;

    if manifest.payload.genesis != genesis {
        return Err("upstream catalog genesis does not match /v1/genesis".to_string());
    }

    Ok((genesis, manifest))
}

async fn fetch_bridge_pulses(
    client: &reqwest::Client,
    upstream_base: &str,
    expected_pubkey_hex: &str,
    prev_pulse: &PublicPulse,
    target_pulse: &PublicPulse,
) -> Result<Vec<PublicPulse>, String> {
    let mut expected_prev_hash = prev_pulse.pulse_hash.clone();
    let mut bridged = Vec::new();
    for tick in (prev_pulse.tick_unix_sec + 1)..target_pulse.tick_unix_sec {
        let url = format!("{upstream_base}/v1/beacon/{tick}");
        let pulse: PublicPulse = client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("GET {url} failed: {e}"))?
            .error_for_status()
            .map_err(|e| format!("GET {url} HTTP error: {e}"))?
            .json()
            .await
            .map_err(|e| format!("decode {url} JSON failed: {e}"))?;

        verify_public_pulse(&pulse, expected_pubkey_hex)
            .map_err(|e| format!("bridge pulse {tick} invalid signature: {e}"))?;
        if pulse.tick_unix_sec != tick || pulse.prev_pulse_hash != expected_prev_hash {
            return Err(format!("bridge pulse {tick} failed chain continuity"));
        }
        expected_prev_hash = pulse.pulse_hash.clone();
        bridged.push(pulse);
    }
    if target_pulse.prev_pulse_hash != expected_prev_hash {
        return Err("target pulse failed bridged prev_pulse_hash continuity".to_string());
    }
    Ok(bridged)
}

async fn update_relay_head(state: &AppState, pulse: &PublicPulse) {
    if let Ok(bytes) = hex::decode(&pulse.pulse_hash) {
        if bytes.len() == 32 {
            let mut arr = [0u8; 32];
            arr.copy_from_slice(&bytes);
            *state.last_pulse_hash.lock().await = arr;
        }
    }
    *state.last_tick.lock().await = pulse.tick_unix_sec;
}

async fn ingest_verified_frame(
    state: &AppState,
    client: &reqwest::Client,
    upstream_base: &str,
    genesis: &WorldGenesis,
    msg: StreamTickMessage,
    first_frame_after_connect: bool,
) -> Result<(), String> {
    let computed_merkle_root = hex::encode(BuoyMerkleTree::from_buoy_states(&msg.buoys).root());
    if computed_merkle_root != msg.pulse.buoys_merkle_root {
        return Err(format!(
            "buoys merkle root mismatch at tick {}: pulse={}, computed={}",
            msg.pulse.tick_unix_sec, msg.pulse.buoys_merkle_root, computed_merkle_root
        ));
    }
    let computed_basins_root = hex::encode(BasinMerkleTree::from_basin_states(&msg.basins).root());
    if (!msg.basins.is_empty() || !msg.basins_merkle_root.is_empty())
        && computed_basins_root != msg.basins_merkle_root
    {
        return Err(format!(
            "basins merkle root mismatch at tick {}: frame={}, computed={}",
            msg.pulse.tick_unix_sec, msg.basins_merkle_root, computed_basins_root
        ));
    }

    let mut ingested_envelope: Option<StreamDeltaEnvelope> = None;
    let gap_check = {
        let mut ring = state.ring.write().await;
        match verify_and_ingest_relay_tick(&genesis.beacon_pubkey_hex, msg.clone(), &mut ring) {
            Ok(env) => {
                ingested_envelope = Some(env);
                None
            }
            Err(err) => {
                if !first_frame_after_connect {
                    return Err(err);
                }
                match ring.latest_pulse() {
                    Some(prev) if msg.pulse.tick_unix_sec > prev.tick_unix_sec + 1 => Some(prev),
                    _ => return Err(err),
                }
            }
        }
    };

    if let Some(prev_pulse) = gap_check {
        verify_public_pulse(&msg.pulse, &genesis.beacon_pubkey_hex)
            .map_err(|e| format!("invalid pulse signature on reconnect: {e}"))?;
        if msg.pulse.architect_version != genesis.architect_version {
            return Err(format!(
                "architect_version mismatch on reconnect: expected {}, got {}",
                genesis.architect_version, msg.pulse.architect_version
            ));
        }
        if msg.pulse.spec_sha256 != genesis.spec_sha256 {
            return Err(format!(
                "spec_sha256 mismatch on reconnect: expected {}, got {}",
                genesis.spec_sha256, msg.pulse.spec_sha256
            ));
        }

        let gap_secs = msg.pulse.tick_unix_sec - prev_pulse.tick_unix_sec;
        if gap_secs <= MAX_RING_PULSES as i64 {
            let bridged = fetch_bridge_pulses(
                client,
                upstream_base,
                &genesis.beacon_pubkey_hex,
                &prev_pulse,
                &msg.pulse,
            )
            .await?;
            let mut ring = state.ring.write().await;
            for p in bridged {
                let empty_msg = StreamTickMessage {
                    pulse: p,
                    buoys: vec![],
                    active_waves: vec![],
                    bio_events: vec![],
                    maritime_events: vec![],
                    kraken_alerts: vec![],
                    basins: vec![],
                    basins_merkle_root: String::new(),
                };
                verify_and_ingest_relay_tick(&genesis.beacon_pubkey_hex, empty_msg, &mut ring)?;
            }
            ingested_envelope = Some(verify_and_ingest_relay_tick(
                &genesis.beacon_pubkey_hex,
                msg.clone(),
                &mut ring,
            )?);
        } else {
            tracing::warn!(
                gap_secs,
                "relay reconnect gap exceeded 60s ring window; resetting ring to verified genesis"
            );
            let mut reset_ring = InMemoryRingSink::new(genesis.clone());
            ingested_envelope = Some(verify_and_ingest_relay_tick(
                &genesis.beacon_pubkey_hex,
                msg.clone(),
                &mut reset_ring,
            )?);
            *state.ring.write().await = reset_ring;
        }
    }

    update_relay_head(state, &msg.pulse).await;
    if let Some(envelope) = ingested_envelope {
        let _ = state.delta_tx.send(envelope);
    }
    let _ = state.stream_tx.send(msg);
    Ok(())
}

async fn run_relay_session(
    state: &Arc<AppState>,
    client: &reqwest::Client,
    upstream_base: &str,
    ws_url: &str,
    backoff_secs: &mut u64,
) -> Result<(), String> {
    let (genesis, manifest) =
        fetch_and_verify_upstream_metadata(state, client, upstream_base).await?;

    // Hydrate state.ring BEFORE exposing upstream_catalog so /v1/genesis & /.well-known never see unhydrated ring
    {
        let mut ring = state.ring.write().await;
        if ring.genesis() != &genesis {
            *ring = InMemoryRingSink::new(genesis.clone());
            *state.last_pulse_hash.lock().await = [0u8; 32];
            *state.last_tick.lock().await = 0;
        }
    }
    *state.upstream_catalog.write().await = Some(manifest);

    let (mut ws_stream, _) = tokio::time::timeout(WS_CONNECT_TIMEOUT, connect_async(ws_url))
        .await
        .map_err(|_| {
            format!(
                "WebSocket connect to {ws_url} timed out after {}s",
                WS_CONNECT_TIMEOUT.as_secs()
            )
        })?
        .map_err(|e| format!("WebSocket connect to {ws_url} failed: {e}"))?;

    tracing::info!(
        upstream = %upstream_base,
        ws_url = %ws_url,
        world_id = %genesis.world_id,
        beacon_pubkey = %genesis.beacon_pubkey_hex,
        "relay connected and verified upstream catalog"
    );

    let mut first_frame_after_connect = true;
    loop {
        let next_item = tokio::time::timeout(WS_READ_TIMEOUT, ws_stream.next())
            .await
            .map_err(|_| {
                format!(
                    "WebSocket read timed out after {}s without upstream frame",
                    WS_READ_TIMEOUT.as_secs()
                )
            })?;
        let Some(frame_res) = next_item else {
            break;
        };
        let frame = frame_res.map_err(|e| format!("WebSocket read error: {e}"))?;
        let msg = match frame {
            Message::Text(text) => match serde_json::from_str::<StreamTickMessage>(text.as_str()) {
                Ok(m) => m,
                Err(e) => {
                    tracing::warn!(error = %e, "ignoring malformed upstream text frame");
                    continue;
                }
            },
            Message::Binary(bytes) => {
                match serde_json::from_slice::<StreamTickMessage>(bytes.as_ref()) {
                    Ok(m) => m,
                    Err(e) => {
                        tracing::warn!(error = %e, "ignoring malformed upstream binary frame");
                        continue;
                    }
                }
            }
            Message::Ping(_) | Message::Pong(_) | Message::Frame(_) => continue,
            Message::Close(_) => return Err("upstream closed WebSocket stream".to_string()),
        };

        match ingest_verified_frame(
            state,
            client,
            upstream_base,
            &genesis,
            msg,
            first_frame_after_connect,
        )
        .await
        {
            Ok(()) => {
                *backoff_secs = 1;
                first_frame_after_connect = false;
            }
            Err(reason) => {
                tracing::warn!(
                    %reason,
                    first_frame_after_connect,
                    "rejected unverified upstream relay tick"
                );
                if first_frame_after_connect {
                    return Err(format!(
                        "initial upstream stream verification failed: {reason}"
                    ));
                }
            }
        }
    }

    Err("upstream WebSocket stream ended".to_string())
}

/// Spawns the verifying `--mode relay` synchronization task.
///
/// Fetches and verifies `/v1/genesis` and `/v1/catalog/v1`, hydrates `state.ring`,
/// streams `StreamTickMessage` frames from `ws(s)://<upstream>/v1/stream`, verifies every
/// tick in RAM before mutating state or re-broadcasting on `state.stream_tx`, and reconnects
/// with exponential backoff (`1s..30s`).
pub fn spawn_relay_loop(state: Arc<AppState>, upstream_http_base: String) -> JoinHandle<()> {
    tokio::spawn(async move {
        let upstream_base = upstream_http_base.trim().trim_end_matches('/').to_string();
        let ws_url = match derive_ws_stream_url(&upstream_base) {
            Ok(url) => url,
            Err(err) => {
                tracing::error!(error = %err, "invalid upstream URL for relay mode");
                return;
            }
        };

        let client = match reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
        {
            Ok(c) => c,
            Err(err) => {
                tracing::error!(error = %err, "failed to construct relay HTTP client");
                return;
            }
        };

        let mut backoff_secs = 1_u64;
        loop {
            if let Err(err) =
                run_relay_session(&state, &client, &upstream_base, &ws_url, &mut backoff_secs).await
            {
                tracing::warn!(
                    error = %err,
                    backoff_secs,
                    upstream = %upstream_base,
                    "relay session disconnected; reconnecting after backoff"
                );
            }
            tokio::time::sleep(Duration::from_secs(backoff_secs)).await;
            backoff_secs = backoff_secs
                .saturating_mul(2)
                .min(MAX_RECONNECT_BACKOFF_SECS);
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{AppConfig, NodeMode};
    use digitalterrakey_crypto::{architect_v1_spec_sha256_hex, BeaconSigner};
    use digitalterrakey_domain::{
        EntropyHealth, WorldGenesis, ARCHITECT_VERSION, DTK_CATALOG_VERSION,
    };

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
        let pulse = signer.sign_pulse(
            2_001,
            [0u8; 32],
            [1u8; 32],
            [2u8; 32],
            EntropyHealth::Healthy,
            1,
            0,
            0,
        );
        let valid_msg = StreamTickMessage {
            pulse: pulse.clone(),
            buoys: vec![],
            active_waves: vec![],
            bio_events: vec![],
            maritime_events: vec![],
            kraken_alerts: vec![],
            basins: vec![],
            basins_merkle_root: String::new(),
        };
        let env1 = verify_and_ingest_relay_tick(&pubkey, valid_msg.clone(), &mut ring).unwrap();
        assert_eq!(env1.existence_seq, 0);
        assert_eq!(ring.retained_pulse_count(), 1);

        // Tamper 1 character of pulse_hash -> relay MUST reject without mutating ring
        let mut bad_pulse = pulse.clone();
        bad_pulse.pulse_hash.replace_range(
            0..1,
            if bad_pulse.pulse_hash.starts_with('0') {
                "1"
            } else {
                "0"
            },
        );
        let tampered_msg = StreamTickMessage {
            pulse: bad_pulse,
            buoys: vec![],
            active_waves: vec![],
            bio_events: vec![],
            maritime_events: vec![],
            kraken_alerts: vec![],
            basins: vec![],
            basins_merkle_root: String::new(),
        };
        assert!(verify_and_ingest_relay_tick(&pubkey, tampered_msg, &mut ring).is_err());
        assert_eq!(ring.retained_pulse_count(), 1);

        // Tamper 1 character of signature_hex -> MUST reject
        let mut bad_sig_pulse = pulse.clone();
        bad_sig_pulse.signature_hex.replace_range(
            0..1,
            if bad_sig_pulse.signature_hex.starts_with('0') {
                "1"
            } else {
                "0"
            },
        );
        assert!(verify_and_ingest_relay_tick(
            &pubkey,
            StreamTickMessage {
                pulse: bad_sig_pulse,
                buoys: vec![],
                active_waves: vec![],
                bio_events: vec![],
                maritime_events: vec![],
                kraken_alerts: vec![],
                basins: vec![],
                basins_merkle_root: String::new(),
            },
            &mut ring,
        )
        .is_err());
        assert_eq!(ring.retained_pulse_count(), 1);

        // Replay same tick -> MUST reject
        assert!(verify_and_ingest_relay_tick(&pubkey, valid_msg, &mut ring).is_err());
        assert_eq!(ring.retained_pulse_count(), 1);

        // Step-back tick -> MUST reject
        let older_pulse = signer.sign_pulse(
            2_000,
            [0u8; 32],
            [1u8; 32],
            [2u8; 32],
            EntropyHealth::Healthy,
            1,
            0,
            0,
        );
        assert!(verify_and_ingest_relay_tick(
            &pubkey,
            StreamTickMessage {
                pulse: older_pulse,
                buoys: vec![],
                active_waves: vec![],
                bio_events: vec![],
                maritime_events: vec![],
                kraken_alerts: vec![],
                basins: vec![],
                basins_merkle_root: String::new(),
            },
            &mut ring,
        )
        .is_err());
        assert_eq!(ring.retained_pulse_count(), 1);

        // Fork (valid signature at tick 2_002, wrong prev_pulse_hash) -> MUST reject
        let fork_pulse = signer.sign_pulse(
            2_002,
            [0xaa_u8; 32],
            [1u8; 32],
            [2u8; 32],
            EntropyHealth::Healthy,
            1,
            0,
            0,
        );
        assert!(verify_and_ingest_relay_tick(
            &pubkey,
            StreamTickMessage {
                pulse: fork_pulse,
                buoys: vec![],
                active_waves: vec![],
                bio_events: vec![],
                maritime_events: vec![],
                kraken_alerts: vec![],
                basins: vec![],
                basins_merkle_root: String::new(),
            },
            &mut ring,
        )
        .is_err());
        assert_eq!(ring.retained_pulse_count(), 1);

        // Wrong expected pubkey -> MUST reject
        let prev_bytes: [u8; 32] = hex::decode(&pulse.pulse_hash).unwrap().try_into().unwrap();
        let next_pulse = signer.sign_pulse(
            2_002,
            prev_bytes,
            [1u8; 32],
            [2u8; 32],
            EntropyHealth::Healthy,
            1,
            0,
            0,
        );
        let wrong_signer = BeaconSigner::from_seed([99u8; 32]);
        assert!(verify_and_ingest_relay_tick(
            &wrong_signer.public_key_hex(),
            StreamTickMessage {
                pulse: next_pulse.clone(),
                buoys: vec![],
                active_waves: vec![],
                bio_events: vec![],
                maritime_events: vec![],
                kraken_alerts: vec![],
                basins: vec![],
                basins_merkle_root: String::new(),
            },
            &mut ring,
        )
        .is_err());
        assert_eq!(ring.retained_pulse_count(), 1);

        // Valid chained second tick -> accepted
        let env2 = verify_and_ingest_relay_tick(
            &pubkey,
            StreamTickMessage {
                pulse: next_pulse,
                buoys: vec![],
                active_waves: vec![],
                bio_events: vec![],
                maritime_events: vec![],
                kraken_alerts: vec![],
                basins: vec![],
                basins_merkle_root: String::new(),
            },
            &mut ring,
        )
        .unwrap();
        assert_eq!(env2.existence_seq, 1);
        assert_eq!(ring.retained_pulse_count(), 2);
    }

    #[test]
    fn derive_ws_stream_url_converts_http_and_https_and_rejects_invalid() {
        assert_eq!(
            derive_ws_stream_url("http://127.0.0.1:8080").unwrap(),
            "ws://127.0.0.1:8080/v1/stream"
        );
        assert_eq!(
            derive_ws_stream_url("http://127.0.0.1:8080/").unwrap(),
            "ws://127.0.0.1:8080/v1/stream"
        );
        assert_eq!(
            derive_ws_stream_url("https://relay.digitalterrakey.com").unwrap(),
            "wss://relay.digitalterrakey.com/v1/stream"
        );
        assert_eq!(
            derive_ws_stream_url("https://relay.digitalterrakey.com/edge/").unwrap(),
            "wss://relay.digitalterrakey.com/edge/v1/stream"
        );
        assert!(derive_ws_stream_url("ws://127.0.0.1:8080").is_err());
        assert!(derive_ws_stream_url("http://").is_err());
        assert!(derive_ws_stream_url("").is_err());
    }

    #[test]
    fn app_config_parses_relay_mode_upstream_and_cli_args() {
        let default_cfg = AppConfig::from_lookup(|_| None).unwrap();
        assert_eq!(default_cfg.node_mode, NodeMode::Primary);
        assert!(default_cfg.upstream_url.is_none());
        assert!(default_cfg.expected_beacon_pubkey_hex.is_none());

        let mut env_cfg = AppConfig::from_lookup(|k| match k {
            "DIGITALTERRAKEY_NODE_MODE" => Some("relay".into()),
            "DIGITALTERRAKEY_UPSTREAM_URL" => Some("https://beacon.example.com/".into()),
            "DIGITALTERRAKEY_EXPECTED_BEACON_PUBKEY_HEX" => Some("ab".repeat(32)),
            _ => None,
        })
        .unwrap();
        assert_eq!(env_cfg.node_mode, NodeMode::Relay);
        assert_eq!(
            env_cfg.upstream_url.as_deref(),
            Some("https://beacon.example.com/")
        );
        assert_eq!(
            env_cfg.expected_beacon_pubkey_hex.as_deref(),
            Some("ab".repeat(32).as_str())
        );

        env_cfg
            .apply_cli_args([
                "--mode".to_string(),
                "primary".to_string(),
                "--upstream=http://127.0.0.1:8080".to_string(),
            ])
            .unwrap();
        assert_eq!(env_cfg.node_mode, NodeMode::Primary);
        assert_eq!(
            env_cfg.upstream_url.as_deref(),
            Some("http://127.0.0.1:8080")
        );

        assert!(env_cfg
            .apply_cli_args(["--mode".to_string(), "invalid".to_string()])
            .is_err());

        // Uppercase 64-hex CLI pin must normalize to lowercase; invalid length/hex must fail
        env_cfg
            .apply_cli_args([format!("--expected-pubkey={}", "CD".repeat(32))])
            .unwrap();
        assert_eq!(
            env_cfg.expected_beacon_pubkey_hex.as_deref(),
            Some("cd".repeat(32).as_str())
        );
        assert!(env_cfg
            .apply_cli_args(["--expected-pubkey".into(), "ab".repeat(31)])
            .is_err());
        assert!(env_cfg
            .apply_cli_args(["--expected-pubkey".into(), "zz".repeat(32)])
            .is_err());
        assert!(env_cfg
            .apply_cli_args(["--expected-pubkey".into(), "   ".into()])
            .is_err());
    }

    #[test]
    fn app_config_validates_node_mode_and_normalizes_expected_pubkey_from_env() {
        // Blank and unset DIGITALTERRAKEY_NODE_MODE default to Primary
        let blank_mode = AppConfig::from_lookup(|k| match k {
            "DIGITALTERRAKEY_NODE_MODE" => Some("   ".into()),
            "DIGITALTERRAKEY_EXPECTED_BEACON_PUBKEY_HEX" => Some("".into()),
            _ => None,
        })
        .unwrap();
        assert_eq!(blank_mode.node_mode, NodeMode::Primary);
        assert!(blank_mode.expected_beacon_pubkey_hex.is_none());

        // Case-insensitive primary / relay parse cleanly
        let primary_upper = AppConfig::from_lookup(|k| match k {
            "DIGITALTERRAKEY_NODE_MODE" => Some("PRIMARY".into()),
            _ => None,
        })
        .unwrap();
        assert_eq!(primary_upper.node_mode, NodeMode::Primary);

        let relay_upper = AppConfig::from_lookup(|k| match k {
            "DIGITALTERRAKEY_NODE_MODE" => Some("RELAY".into()),
            "DIGITALTERRAKEY_EXPECTED_BEACON_PUBKEY_HEX" => Some(format!(" {} ", "EF".repeat(32))),
            _ => None,
        })
        .unwrap();
        assert_eq!(relay_upper.node_mode, NodeMode::Relay);
        assert_eq!(
            relay_upper.expected_beacon_pubkey_hex.as_deref(),
            Some("ef".repeat(32).as_str())
        );

        // Unrecognized non-empty node mode (e.g. typo "realy") MUST fail closed
        assert!(AppConfig::from_lookup(|k| match k {
            "DIGITALTERRAKEY_NODE_MODE" => Some("realy".into()),
            _ => None,
        })
        .is_err());

        // Invalid length / non-hex DIGITALTERRAKEY_EXPECTED_BEACON_PUBKEY_HEX MUST fail closed
        assert!(AppConfig::from_lookup(|k| match k {
            "DIGITALTERRAKEY_EXPECTED_BEACON_PUBKEY_HEX" => Some("ab".repeat(31)),
            _ => None,
        })
        .is_err());
        assert!(AppConfig::from_lookup(|k| match k {
            "DIGITALTERRAKEY_EXPECTED_BEACON_PUBKEY_HEX" => Some("ab".repeat(33)),
            _ => None,
        })
        .is_err());
        assert!(AppConfig::from_lookup(|k| match k {
            "DIGITALTERRAKEY_EXPECTED_BEACON_PUBKEY_HEX" => Some("zz".repeat(32)),
            _ => None,
        })
        .is_err());
    }

    #[tokio::test]
    async fn ingest_verified_frame_rejects_altered_or_stripped_buoys_with_valid_signed_pulse() {
        use digitalterrakey_crypto::BuoyMerkleTree;
        use digitalterrakey_domain::{BuoySourceKind, BuoyTickState, TwoCharFragment};

        let signer = BeaconSigner::from_seed([44u8; 32]);
        let pubkey = signer.public_key_hex();
        let genesis = WorldGenesis {
            world_id: "DTK-W01".into(),
            architect_version: ARCHITECT_VERSION.into(),
            catalog_version: DTK_CATALOG_VERSION.into(),
            spec_sha256: architect_v1_spec_sha256_hex(),
            genesis_unix_sec: 2_000,
            beacon_pubkey_hex: pubkey.clone(),
        };
        let mut cfg = AppConfig::in_memory_for_test();
        cfg.node_mode = NodeMode::Relay;
        let state = AppState::new(cfg).unwrap();
        *state.ring.write().await = InMemoryRingSink::new(genesis.clone());

        let buoy = BuoyTickState {
            buoy_id: "NDBC-46026".into(),
            name: "San Francisco Offshore".into(),
            source_kind: BuoySourceKind::NoaaNdbc,
            lat: 37.755,
            lon: -122.839,
            root_hex: "c".repeat(64),
            current_fragment: TwoCharFragment::new('4', 'd').unwrap(),
            last_observed_at_ms: 2_001_000,
        };
        let merkle = BuoyMerkleTree::from_buoy_states(std::slice::from_ref(&buoy));
        let pulse = signer.sign_pulse(
            2_001,
            [0u8; 32],
            merkle.root(),
            [2u8; 32],
            EntropyHealth::Healthy,
            1,
            0,
            0,
        );
        let client = reqwest::Client::new();

        // 1. Valid signed PublicPulse + stripped msg.buoys -> MUST reject before touching ring
        let stripped_msg = StreamTickMessage {
            pulse: pulse.clone(),
            buoys: vec![],
            active_waves: vec![],
            bio_events: vec![],
            maritime_events: vec![],
            kraken_alerts: vec![],
            basins: vec![],
            basins_merkle_root: String::new(),
        };
        let stripped_res = ingest_verified_frame(
            &state,
            &client,
            "http://127.0.0.1:9",
            &genesis,
            stripped_msg,
            false,
        )
        .await;
        assert!(stripped_res.is_err());
        assert_eq!(state.ring.read().await.retained_pulse_count(), 0);

        // 2. Valid signed PublicPulse + altered buoy fragment -> MUST reject before touching ring
        let mut altered_buoy = buoy.clone();
        altered_buoy.current_fragment = TwoCharFragment::new('9', 'f').unwrap();
        let altered_msg = StreamTickMessage {
            pulse: pulse.clone(),
            buoys: vec![altered_buoy],
            active_waves: vec![],
            bio_events: vec![],
            maritime_events: vec![],
            kraken_alerts: vec![],
            basins: vec![],
            basins_merkle_root: String::new(),
        };
        let altered_res = ingest_verified_frame(
            &state,
            &client,
            "http://127.0.0.1:9",
            &genesis,
            altered_msg,
            false,
        )
        .await;
        assert!(altered_res.is_err());
        assert_eq!(state.ring.read().await.retained_pulse_count(), 0);

        // 3. Valid signed PublicPulse + authentic buoys -> accepted
        let valid_msg = StreamTickMessage {
            pulse,
            buoys: vec![buoy],
            active_waves: vec![],
            bio_events: vec![],
            maritime_events: vec![],
            kraken_alerts: vec![],
            basins: vec![],
            basins_merkle_root: String::new(),
        };
        ingest_verified_frame(
            &state,
            &client,
            "http://127.0.0.1:9",
            &genesis,
            valid_msg,
            false,
        )
        .await
        .unwrap();
        assert_eq!(state.ring.read().await.retained_pulse_count(), 1);
    }

    #[tokio::test]
    async fn ingest_verified_frame_validates_spec_before_sixty_sec_ring_reset() {
        use digitalterrakey_crypto::BuoyMerkleTree;

        let signer = BeaconSigner::from_seed([55u8; 32]);
        let pubkey = signer.public_key_hex();
        let real_genesis = WorldGenesis {
            world_id: "DTK-W01".into(),
            architect_version: ARCHITECT_VERSION.into(),
            catalog_version: DTK_CATALOG_VERSION.into(),
            spec_sha256: architect_v1_spec_sha256_hex(),
            genesis_unix_sec: 2_000,
            beacon_pubkey_hex: pubkey.clone(),
        };
        let mut cfg = AppConfig::in_memory_for_test();
        cfg.node_mode = NodeMode::Relay;
        let state = AppState::new(cfg).unwrap();
        *state.ring.write().await = InMemoryRingSink::new(real_genesis);

        let empty_root = BuoyMerkleTree::from_buoy_states(&[]).root();
        let p0 = signer.sign_pulse(
            2_001,
            [0u8; 32],
            empty_root,
            [2u8; 32],
            EntropyHealth::Healthy,
            0,
            0,
            0,
        );
        let client = reqwest::Client::new();
        ingest_verified_frame(
            &state,
            &client,
            "http://127.0.0.1:9",
            &WorldGenesis {
                world_id: "DTK-W01".into(),
                architect_version: ARCHITECT_VERSION.into(),
                catalog_version: DTK_CATALOG_VERSION.into(),
                spec_sha256: architect_v1_spec_sha256_hex(),
                genesis_unix_sec: 2_000,
                beacon_pubkey_hex: pubkey.clone(),
            },
            StreamTickMessage {
                pulse: p0.clone(),
                buoys: vec![],
                active_waves: vec![],
                bio_events: vec![],
                maritime_events: vec![],
                kraken_alerts: vec![],
                basins: vec![],
                basins_merkle_root: String::new(),
            },
            false,
        )
        .await
        .unwrap();
        assert_eq!(state.ring.read().await.retained_pulse_count(), 1);

        // Send frame with gap > 60s whose spec_sha256 mismatches expected genesis -> MUST NOT wipe ring
        let mismatched_genesis = WorldGenesis {
            world_id: "DTK-W01".into(),
            architect_version: ARCHITECT_VERSION.into(),
            catalog_version: DTK_CATALOG_VERSION.into(),
            spec_sha256: "00".repeat(32),
            genesis_unix_sec: 2_000,
            beacon_pubkey_hex: pubkey,
        };
        let p_future = signer.sign_pulse(
            2_100,
            [0u8; 32],
            empty_root,
            [2u8; 32],
            EntropyHealth::Healthy,
            0,
            0,
            0,
        );
        let res = ingest_verified_frame(
            &state,
            &client,
            "http://127.0.0.1:9",
            &mismatched_genesis,
            StreamTickMessage {
                pulse: p_future,
                buoys: vec![],
                active_waves: vec![],
                bio_events: vec![],
                maritime_events: vec![],
                kraken_alerts: vec![],
                basins: vec![],
                basins_merkle_root: String::new(),
            },
            true,
        )
        .await;
        assert!(res.is_err());
        assert_eq!(state.ring.read().await.retained_pulse_count(), 1);
        assert_eq!(
            state.ring.read().await.latest_pulse().unwrap().pulse_hash,
            p0.pulse_hash
        );
    }

    #[tokio::test]
    async fn run_relay_session_recycles_on_bridge_404_when_first_frame_has_gap() {
        use crate::build_router;
        use crate::ticker::run_single_tick;

        let primary_cfg = AppConfig::from_lookup(|k| match k {
            "DIGITALTERRAKEY_WORLD_ID" => Some("DTK-W01".into()),
            "DIGITALTERRAKEY_GENESIS_UNIX_SEC" => Some("1796600000".into()),
            "DIGITALTERRAKEY_BEACON_SEED_HEX" => Some("66".repeat(32)),
            "DIGITALTERRAKEY_CATALOG_PATH" => Some(":memory:".into()),
            "DIGITALTERRAKEY_DB_PATH" => Some(":memory:".into()),
            "DIGITALTERRAKEY_ENABLE_LIVE_INGESTORS" => Some("false".into()),
            _ => None,
        })
        .unwrap();
        let primary_state = AppState::new(primary_cfg).unwrap();
        let primary_genesis = primary_state.ring.read().await.genesis().clone();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let base = format!("http://{addr}");
        let srv = tokio::spawn({
            let st = primary_state.clone();
            async move {
                let _ = axum::serve(listener, build_router(st)).await;
            }
        });

        let relay_cfg = AppConfig::from_lookup(|k| match k {
            "DIGITALTERRAKEY_NODE_MODE" => Some("relay".into()),
            "DIGITALTERRAKEY_UPSTREAM_URL" => Some(base.clone()),
            _ => None,
        })
        .unwrap();
        let relay_state = AppState::new(relay_cfg).unwrap();
        {
            let mut ring = relay_state.ring.write().await;
            *ring = InMemoryRingSink::new(primary_genesis.clone());
            // Pre-seed relay at tick 1_796_600_000; primary never had tick 1_796_600_001
            let p0 = primary_state.signer.sign_pulse(
                1_796_600_000,
                [0u8; 32],
                [1u8; 32],
                [2u8; 32],
                EntropyHealth::Healthy,
                0,
                0,
                0,
            );
            ring.record_tick(p0, vec![], vec![]);
        }

        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(5))
            .build()
            .unwrap();
        let ws_url = derive_ws_stream_url(&base).unwrap();
        let mut backoff = 1_u64;

        let sess_task = tokio::spawn({
            let st = relay_state.clone();
            let b = base.clone();
            async move { run_relay_session(&st, &client, &b, &ws_url, &mut backoff).await }
        });

        tokio::time::timeout(Duration::from_secs(3), async {
            while primary_state.stream_tx.receiver_count() < 1 {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap();

        // Primary jumps straight to tick 1_796_600_002 -> /v1/beacon/1796600001 returns 404 -> session must recycle (Err)
        let _ = run_single_tick(&primary_state, 1_796_600_002).await;
        let res = tokio::time::timeout(Duration::from_secs(3), sess_task)
            .await
            .expect("session exited cleanly on unbridgeable gap instead of looping forever")
            .unwrap();
        assert!(res.is_err());

        srv.abort();
    }

    #[tokio::test]
    async fn relay_uses_state_config_expected_pubkey_without_env_fallback() {
        use crate::build_router;

        struct EnvGuard(&'static str);
        impl Drop for EnvGuard {
            fn drop(&mut self) {
                std::env::remove_var(self.0);
            }
        }

        let mut primary_cfg = AppConfig::in_memory_for_test();
        primary_cfg.beacon_seed = [0x88_u8; 32];
        let primary_state = AppState::new(primary_cfg).unwrap();
        let primary_pubkey = primary_state.signer.public_key_hex();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let base = format!("http://{addr}");
        let srv = tokio::spawn({
            let st = primary_state.clone();
            async move {
                let _ = axum::serve(listener, build_router(st)).await;
            }
        });

        // Set a mismatched pubkey in process env; relay with expected_beacon_pubkey_hex=None must ignore env
        let _guard = EnvGuard("DIGITALTERRAKEY_EXPECTED_BEACON_PUBKEY_HEX");
        std::env::set_var("DIGITALTERRAKEY_EXPECTED_BEACON_PUBKEY_HEX", "00".repeat(32));

        let mut relay_cfg = AppConfig::in_memory_for_test();
        relay_cfg.node_mode = NodeMode::Relay;
        relay_cfg.expected_beacon_pubkey_hex = None;
        let relay_state = AppState::new(relay_cfg).unwrap();

        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(5))
            .build()
            .unwrap();
        let res = fetch_and_verify_upstream_metadata(&relay_state, &client, &base).await;
        assert!(
            res.is_ok(),
            "relay must read solely from state.config.expected_beacon_pubkey_hex without env fallback: {res:?}"
        );

        // Pinning via uppercase 64-hex env var via from_lookup normalizes and verifies cleanly
        let env_pinned_cfg = AppConfig::from_lookup(|k| match k {
            "DIGITALTERRAKEY_NODE_MODE" => Some("relay".into()),
            "DIGITALTERRAKEY_EXPECTED_BEACON_PUBKEY_HEX" => {
                Some(primary_pubkey.to_ascii_uppercase())
            }
            "DIGITALTERRAKEY_CATALOG_PATH" => Some(":memory:".into()),
            "DIGITALTERRAKEY_DB_PATH" => Some(":memory:".into()),
            _ => None,
        })
        .unwrap();
        assert_eq!(
            env_pinned_cfg.expected_beacon_pubkey_hex.as_deref(),
            Some(primary_pubkey.as_str())
        );
        let env_pinned_state = AppState::new(env_pinned_cfg).unwrap();
        assert!(
            fetch_and_verify_upstream_metadata(&env_pinned_state, &client, &base)
                .await
                .is_ok()
        );

        // Pinning via CLI uppercase 64-hex normalizes and verifies cleanly
        let mut pinned_cfg = AppConfig::in_memory_for_test();
        pinned_cfg.node_mode = NodeMode::Relay;
        pinned_cfg
            .apply_cli_args([format!(
                "--expected-pubkey={}",
                primary_pubkey.to_ascii_uppercase()
            )])
            .unwrap();
        let pinned_state = AppState::new(pinned_cfg).unwrap();
        assert!(
            fetch_and_verify_upstream_metadata(&pinned_state, &client, &base)
                .await
                .is_ok()
        );

        // Mismatched state.config pin still fails closed
        let mut bad_cfg = AppConfig::in_memory_for_test();
        bad_cfg.node_mode = NodeMode::Relay;
        bad_cfg.expected_beacon_pubkey_hex = Some("ff".repeat(32));
        let bad_state = AppState::new(bad_cfg).unwrap();
        let err = fetch_and_verify_upstream_metadata(&bad_state, &client, &base)
            .await
            .unwrap_err();
        assert!(err.contains("ERR_BEACON_KEY_MISMATCH"));

        srv.abort();
    }

    #[tokio::test]
    async fn ingest_verified_frame_verifies_basins_merkle_root_and_publishes_delta_tx() {
        use digitalterrakey_crypto::compute_basin_leaf_digest;
        use digitalterrakey_domain::{BasinTickState, TwoCharFragment, WaterBodyKind};

        let signer = BeaconSigner::from_seed([71u8; 32]);
        let pubkey = signer.public_key_hex();
        let genesis = WorldGenesis {
            world_id: "DTK-W01".into(),
            architect_version: ARCHITECT_VERSION.into(),
            catalog_version: DTK_CATALOG_VERSION.into(),
            spec_sha256: architect_v1_spec_sha256_hex(),
            genesis_unix_sec: 2_000,
            beacon_pubkey_hex: pubkey,
        };
        let mut cfg = AppConfig::in_memory_for_test();
        cfg.node_mode = NodeMode::Relay;
        let state = AppState::new(cfg).unwrap();
        *state.ring.write().await = InMemoryRingSink::new(genesis.clone());
        let mut delta_rx = state.delta_tx.subscribe();

        let basin = BasinTickState {
            basin_id: "lake:chapala".into(),
            display_name: "Chapala".into(),
            kind: WaterBodyKind::Lake,
            approx_city: Some("Guadalajara".into()),
            approx_country: Some("MX".into()),
            approx_lat: Some(20.3),
            approx_lon: Some(-103.0),
            observed_hz: 1.0,
            expected_hz: 1.0,
            current_fragment: TwoCharFragment::new('4', 'c').unwrap(),
            leaf_hash_hex: hex::encode(compute_basin_leaf_digest(
                "lake:chapala",
                b"evt1",
                2_001_000,
            )),
            last_event_at_ms: 2_001_000,
        };
        let basins_root = hex::encode(
            BasinMerkleTree::from_basin_states(std::slice::from_ref(&basin)).root(),
        );
        let empty_buoy_root = BuoyMerkleTree::from_buoy_states(&[]).root();
        let pulse = signer.sign_pulse(
            2_001,
            [0u8; 32],
            empty_buoy_root,
            [2u8; 32],
            EntropyHealth::Healthy,
            0,
            0,
            0,
        );
        let client = reqwest::Client::new();

        // Tampered basins_merkle_root must be rejected before mutating ring or delta_tx
        let bad_msg = StreamTickMessage {
            pulse: pulse.clone(),
            buoys: vec![],
            active_waves: vec![],
            bio_events: vec![],
            maritime_events: vec![],
            kraken_alerts: vec![],
            basins: vec![basin.clone()],
            basins_merkle_root: "ff".repeat(32),
        };
        assert!(ingest_verified_frame(
            &state,
            &client,
            "http://127.0.0.1:9",
            &genesis,
            bad_msg,
            false,
        )
        .await
        .is_err());
        assert_eq!(state.ring.read().await.retained_pulse_count(), 0);
        assert!(delta_rx.try_recv().is_err());

        // Valid basins_merkle_root succeeds and forwards StreamDeltaEnvelope on delta_tx
        let valid_msg = StreamTickMessage {
            pulse,
            buoys: vec![],
            active_waves: vec![],
            bio_events: vec![],
            maritime_events: vec![],
            kraken_alerts: vec![],
            basins: vec![basin],
            basins_merkle_root: basins_root.clone(),
        };
        ingest_verified_frame(
            &state,
            &client,
            "http://127.0.0.1:9",
            &genesis,
            valid_msg,
            false,
        )
        .await
        .unwrap();

        let env = delta_rx.try_recv().expect("delta_tx received verified envelope");
        assert_eq!(env.delta.active_basins_count, 1);
        assert_eq!(env.delta.active_basins[0].basin_id, "lake:chapala");
        assert_eq!(env.delta.basins_merkle_root, basins_root);
    }
}
