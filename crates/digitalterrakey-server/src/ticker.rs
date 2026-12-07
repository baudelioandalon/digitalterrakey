use crate::queues::{PriorityMessage, QueueIngestItem};
use crate::state::AppState;
use digitalterrakey_crypto::{hash_basin_batch_mix, BasinMerkleTree, BuoyMerkleTree};
use digitalterrakey_domain::{
    BioSnapshotReceipt, FaceCheckEventKind, StreamTickMessage, TideEvent, TideSourceKind,
};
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

pub fn next_monotonic_tick(now_sec: i64, prev_tick: i64) -> i64 {
    if prev_tick > 0 {
        now_sec.max(prev_tick + 1)
    } else {
        now_sec
    }
}

pub async fn run_single_tick(state: &Arc<AppState>, tick_unix_sec: i64) -> StreamTickMessage {
    let prev = *state.last_pulse_hash.lock().await;
    let tick_out = {
        let mut wave = state.wave.lock().await;
        wave.advance_tick(tick_unix_sec, prev)
    };
    let merkle = BuoyMerkleTree::from_buoy_states(&tick_out.buoys);
    let basins_merkle = BasinMerkleTree::from_basin_states(&tick_out.basins).root();
    let basins_merkle_hex = hex::encode(basins_merkle);
    let effective_tide_hash = if !tick_out.basins.is_empty() {
        hash_basin_batch_mix(tick_out.tide_batch_hash, &basins_merkle)
    } else {
        tick_out.tide_batch_hash
    };
    let pulse = state.signer.sign_pulse(
        tick_unix_sec,
        prev,
        merkle.root(),
        effective_tide_hash,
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

    let delta_envelope = {
        let mut ring = state.ring.write().await;
        ring.record_tick_with_basins(
            pulse.clone(),
            tick_out.buoys.clone(),
            tick_out.bio_events.clone(),
            tick_out.basins.clone(),
            basins_merkle_hex.clone(),
        )
    };

    if state.config.archive_pulses_to_sqlite {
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
            if bio.event_kind == FaceCheckEventKind::Consume {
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
        basins: tick_out.basins,
        basins_merkle_root: basins_merkle_hex,
    };
    let _ = state.delta_tx.send(delta_envelope);
    let _ = state.stream_tx.send(msg.clone());
    msg
}

pub async fn process_priority_item(state: &Arc<AppState>, item: QueueIngestItem) {
    match item {
        QueueIngestItem::Ingest(msg) => match msg {
            IngestMessage::PingCurrent(pc) => {
                if state.config.archive_pulses_to_sqlite {
                    let _ = state.store.lock().await.upsert_ping_current(&pc);
                }
                let fetched_at_ns = u64::try_from(pc.probed_at_ms)
                    .unwrap_or(0)
                    .saturating_mul(1_000_000);
                let mut wave = state.wave.lock().await;
                wave.push_tide_event(TideEvent {
                    source_kind: TideSourceKind::RssAtom,
                    source_id: pc.target_id,
                    lat: Some(pc.lat),
                    lon: Some(pc.lon),
                    fetched_at_ns,
                    fragment: pc.fragment,
                });
            }
            IngestMessage::Buoy(t) => state.wave.lock().await.upsert_buoy_telemetry(t),
            IngestMessage::BuoyOriginAndTelemetry(o, t) => {
                state.wave.lock().await.register_or_update_buoy(o, t);
            }
            IngestMessage::Tide(e) => state.wave.lock().await.push_tide_event(e),
            IngestMessage::Bio(b) => state.wave.lock().await.push_bio_event(b),
            IngestMessage::Maritime(m) => state.wave.lock().await.push_maritime_event(m),
            IngestMessage::Kraken(k) => state.wave.lock().await.push_kraken_alert(k),
        },
        QueueIngestItem::BasinPulse(basin_pulse) => {
            state.wave.lock().await.push_basin_pulse(basin_pulse);
        }
    }
}

pub fn spawn_tick_loop(state: Arc<AppState>, mut rx: Receiver<IngestMessage>) -> JoinHandle<()> {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(1));
        loop {
            tokio::select! {
                maybe_msg = rx.recv() => {
                    let Some(msg) = maybe_msg else {
                        break;
                    };
                    process_priority_item(&state, QueueIngestItem::Ingest(msg)).await;
                }
                _ = interval.tick() => {
                    let prev_tick = *state.last_tick.lock().await;
                    let tick = next_monotonic_tick(current_unix_sec(), prev_tick);
                    let _ = run_single_tick(&state, tick).await;
                }
            }
        }
    })
}

/// Runs the 1 Hz primary tick loop with strict priority across the 3 isolated ingest queues:
/// `physical_rx` (buoys/lighthouses) -> `verified_rx` (FaceCheck/`dtk_stream_*`) -> 1 Hz tick -> `public_mcp_rx`.
pub fn spawn_priority_tick_loop(
    state: Arc<AppState>,
    mut physical_rx: Receiver<IngestMessage>,
    mut verified_rx: Receiver<PriorityMessage>,
    mut public_mcp_rx: Receiver<PriorityMessage>,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(1));
        let mut physical_open = true;
        let mut verified_open = true;
        let mut public_mcp_open = true;
        loop {
            if !physical_open && !verified_open && !public_mcp_open {
                break;
            }
            tokio::select! {
                biased;
                maybe_phys = physical_rx.recv(), if physical_open => {
                    match maybe_phys {
                        Some(msg) => {
                            process_priority_item(&state, QueueIngestItem::Ingest(msg)).await;
                        }
                        None => physical_open = false,
                    }
                }
                maybe_ver = verified_rx.recv(), if verified_open => {
                    match maybe_ver {
                        Some(item) => process_priority_item(&state, item).await,
                        None => verified_open = false,
                    }
                }
                _ = interval.tick() => {
                    let prev_tick = *state.last_tick.lock().await;
                    let tick = next_monotonic_tick(current_unix_sec(), prev_tick);
                    let _ = run_single_tick(&state, tick).await;
                }
                maybe_pub = public_mcp_rx.recv(), if public_mcp_open => {
                    match maybe_pub {
                        Some(item) => process_priority_item(&state, item).await,
                        None => public_mcp_open = false,
                    }
                }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::queues::PriorityMessage;
    use crate::state::AppConfig;
    use digitalterrakey_domain::{BasinPulseInput, BuoyTelemetry, TwoCharFragment, WaterBodyKind};

    #[tokio::test]
    async fn priority_loop_drains_physical_before_public_mcp_flood() {
        let state = AppState::new(AppConfig::in_memory_for_test()).unwrap();
        let physical_rx = state.ingest_rx.lock().await.take().unwrap();
        let verified_rx = state.verified_rx.lock().await.take().unwrap();
        let public_mcp_rx = state.public_mcp_rx.lock().await.take().unwrap();

        // Flood public_mcp with 500 items BEFORE physical message
        for i in 0..500_i64 {
            state
                .public_mcp_tx
                .try_send(PriorityMessage::BasinPulse(BasinPulseInput {
                    basin_id: "river:public-global".into(),
                    display_name: "Global Public River".into(),
                    kind: WaterBodyKind::River,
                    expected_hz: 1.0,
                    approx_city: Some("Guadalajara".into()),
                    approx_country: Some("MX".into()),
                    approx_lat: Some(20.7),
                    approx_lon: Some(-103.3),
                    leaf_digest: [u8::try_from(i % 250).unwrap_or(0); 32],
                    fragment: TwoCharFragment::new('3', 'b').unwrap(),
                    occurred_at_ms: 1_796_600_005_000 + i,
                }))
                .unwrap();
        }

        // Enqueue physical buoy telemetry update
        let expected_observed_ms = 1_796_600_005_555_i64;
        state
            .ingest_tx
            .try_send(IngestMessage::Buoy(BuoyTelemetry {
                buoy_id: "NDBC-46026".into(),
                observed_at_ms: expected_observed_ms,
                wave_height_m: Some(2.5),
                dominant_period_s: Some(10.0),
                tide_level_m: None,
                pressure_hpa: Some(1014.0),
                wind_speed_mps: Some(6.0),
                temperature_c: Some(18.0),
                raw_payload_bytes: b"priority-buoy".to_vec(),
            }))
            .unwrap();

        let mut stream_rx = state.stream_tx.subscribe();
        let handle = spawn_priority_tick_loop(
            state.clone(),
            physical_rx,
            verified_rx,
            public_mcp_rx,
        );

        let first_tick = tokio::time::timeout(Duration::from_secs(3), stream_rx.recv())
            .await
            .expect("priority loop emits initial tick")
            .expect("stream channel open");

        let ndbc = first_tick
            .buoys
            .iter()
            .find(|b| b.buoy_id == "NDBC-46026")
            .expect("NDBC-46026 present");
        assert_eq!(
            ndbc.last_observed_at_ms, expected_observed_ms,
            "physical buoy update must be drained with priority over 500 queued public_mcp items"
        );

        handle.abort();
    }
}
