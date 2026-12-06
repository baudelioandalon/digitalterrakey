pub mod engine;
pub mod geo;

pub use engine::*;
pub use geo::*;

#[cfg(test)]
mod tests {
    use super::*;
    use criptokey_domain::*;

    fn sample_buoys() -> Vec<BuoyOrigin> {
        vec![
            BuoyOrigin {
                buoy_id: "B1".into(),
                name: "Pacific".into(),
                source_kind: BuoySourceKind::NoaaNdbc,
                lat: 20.65,
                lon: -105.22,
            },
            BuoyOrigin {
                buoy_id: "B2".into(),
                name: "Atlantic".into(),
                source_kind: BuoySourceKind::NoaaNdbc,
                lat: 25.76,
                lon: -80.19,
            },
            BuoyOrigin {
                buoy_id: "B3".into(),
                name: "Europe".into(),
                source_kind: BuoySourceKind::OpenMeteo,
                lat: 40.41,
                lon: -3.70,
            },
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

        let (q1, v1) =
            engine.sample_field(SpatialPointZoom::new(20.6597000, -103.3496000, 25.0).unwrap());
        let (q2, v2) =
            engine.sample_field(SpatialPointZoom::new(20.6597001, -103.3496000, 25.0).unwrap());
        assert_ne!(v1, v2);
        let diff_bits: u32 = v1
            .iter()
            .zip(v2.iter())
            .map(|(a, b)| (a ^ b).count_ones())
            .sum();
        assert!(
            (200..=312).contains(&diff_bits),
            "avalanche expected ~256/512 bits, got {diff_bits} (q1={q1}, q2={q2})"
        );
    }

    #[test]
    fn health_transitions_to_halted_after_120s_without_sources() {
        let mut engine = WaveEngine::new(sample_buoys());
        let out_initial = engine.advance_tick(1_700_000_001, [0u8; 32]);
        assert_eq!(out_initial.health_status, EntropyHealth::Degraded);
        let out_stale = engine.advance_tick(1_700_000_130, [0u8; 32]);
        assert_eq!(out_stale.health_status, EntropyHealth::Halted);
    }

    #[test]
    fn push_maritime_spawns_lighthouse_wave_and_kraken_feeds_alerts_and_tide_ring() {
        let mut engine = WaveEngine::new(sample_buoys());
        let now_ms = 1_700_000_000_000_i64;
        let lh_frag = TwoCharFragment::new('7', 'd').unwrap();
        let kraken_frag = TwoCharFragment::new('3', 'f').unwrap();

        engine.push_maritime_event(LighthouseDropEvent {
            arrival_id: "arr-1".into(),
            lighthouse_id: "LH-MXMAN".into(),
            port_unlocode: "MXZLO".into(),
            lat: 19.0544,
            lon: -104.3188,
            vessel_ref: "MMSI-345001234".into(),
            drop_kind: MaritimeDropKind::CustomsClearance,
            customs_ref_hash: Some("deadbeef".into()),
            payload_digest_hex: "0123456789abcdef".into(),
            fragment: lh_frag.clone(),
            docked_at_ms: now_ms,
        });

        engine.push_kraken_alert(KrakenAlert {
            alert_id: "krk-1".into(),
            kind: KrakenKind::HoneypotTrip,
            severity: AlertSeverity::High,
            is_simulation: false,
            region_name: "Manzanillo".into(),
            lat: 19.05,
            lon: -104.31,
            radius_km: 800.0,
            summary: "SSH honeypot trip".into(),
            fragment: kraken_frag.clone(),
            detected_at_ms: now_ms,
        });

        let tick1 = engine.advance_tick(1_700_000_001, [2u8; 32]);
        assert_eq!(tick1.maritime_count, 1);
        assert_eq!(tick1.maritime_events.len(), 1);
        assert_eq!(tick1.kraken_alerts.len(), 1);
        assert_eq!(tick1.kraken_alerts[0].alert_id, "krk-1");

        let lh_wave = tick1
            .active_waves
            .iter()
            .find(|w| w.origin_buoy_id == "LH-MXMAN")
            .expect("Lighthouse-origin WaveFront must be spawned");
        assert_eq!(lh_wave.wave_id, "lh-1700000001-LH-MXMAN");
        assert_eq!(lh_wave.seed_fragment, lh_frag);
        assert_eq!(lh_wave.radius_km, 0.0);

        // Verify kraken fragment entered tide_ring (sampled in sample_field and prevents Halted while fresh)
        let pt = SpatialPointZoom::new(19.0544, -104.3188, 12.0).unwrap();
        let (_, field_with_kraken) = engine.sample_field(pt);

        // Compare against an engine without kraken alert (same maritime event, same tick)
        let mut engine_no_kraken = WaveEngine::new(sample_buoys());
        engine_no_kraken.push_maritime_event(LighthouseDropEvent {
            arrival_id: "arr-1".into(),
            lighthouse_id: "LH-MXMAN".into(),
            port_unlocode: "MXZLO".into(),
            lat: 19.0544,
            lon: -104.3188,
            vessel_ref: "MMSI-345001234".into(),
            drop_kind: MaritimeDropKind::CustomsClearance,
            customs_ref_hash: Some("deadbeef".into()),
            payload_digest_hex: "0123456789abcdef".into(),
            fragment: lh_frag,
            docked_at_ms: now_ms,
        });
        engine_no_kraken.advance_tick(1_700_000_001, [2u8; 32]);
        let (_, field_without_kraken) = engine_no_kraken.sample_field(pt);
        assert_ne!(
            field_with_kraken, field_without_kraken,
            "kraken alert fragment must be mixed into tide_ring and affect sample_field"
        );

        // Also advance past 60s and verify wave expands then expires, and tide_ring expires after 60s
        let tick2 = engine.advance_tick(1_700_000_002, [2u8; 32]);
        let lh_wave_t2 = tick2
            .active_waves
            .iter()
            .find(|w| w.origin_buoy_id == "LH-MXMAN")
            .unwrap();
        assert!((lh_wave_t2.radius_km - 1500.0).abs() < 1e-6);

        // After 130s total without new sources, kraken+maritime fragments have expired (>60s) and silence > 120s -> Halted
        let tick_stale = engine.advance_tick(1_700_000_130, [2u8; 32]);
        assert_eq!(tick_stale.health_status, EntropyHealth::Halted);
    }
}
