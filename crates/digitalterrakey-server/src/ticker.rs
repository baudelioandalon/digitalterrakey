use crate::state::AppState;
use digitalterrakey_crypto::BuoyMerkleTree;
use digitalterrakey_domain::{BioSnapshotReceipt, FaceCheckEventKind, StreamTickMessage, TideEvent, TideSourceKind};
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
        let mut ring = state.ring.write().await;
        let _envelope = ring.record_tick(
            pulse.clone(),
            tick_out.buoys.clone(),
            tick_out.bio_events.clone(),
        );
    }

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
    };
    let _ = state.stream_tx.send(msg.clone());
    msg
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
                    match msg {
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
                    }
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
