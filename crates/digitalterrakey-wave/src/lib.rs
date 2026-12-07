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

    #[test]
    fn out_of_order_stale_buoy_telemetry_never_regresses_timestamp_or_triggers_false_halted() {
        let mut engine = WaveEngine::new(sample_buoys());

        // B1 reports fresh telemetry at t=1_700_000_200_000 ms
        engine.upsert_buoy_telemetry(BuoyTelemetry {
            buoy_id: "B1".into(),
            observed_at_ms: 1_700_000_200_000,
            wave_height_m: Some(1.5),
            dominant_period_s: Some(8.0),
            tide_level_m: None,
            pressure_hpa: Some(1013.0),
            wind_speed_mps: Some(4.0),
            temperature_c: Some(20.0),
            raw_payload_bytes: b"fresh-b1".to_vec(),
        });
        let fresh_b1 = engine
            .buoy_states()
            .into_iter()
            .find(|b| b.buoy_id == "B1")
            .unwrap();

        // Out-of-order stale telemetry arrives for B1 (earlier than B1's last_observed_at_ms)
        engine.upsert_buoy_telemetry(BuoyTelemetry {
            buoy_id: "B1".into(),
            observed_at_ms: 1_700_000_000_000,
            wave_height_m: Some(9.9),
            dominant_period_s: Some(1.0),
            tide_level_m: None,
            pressure_hpa: Some(900.0),
            wind_speed_mps: Some(99.0),
            temperature_c: Some(0.0),
            raw_payload_bytes: b"stale-b1".to_vec(),
        });
        let after_stale_b1 = engine
            .buoy_states()
            .into_iter()
            .find(|b| b.buoy_id == "B1")
            .unwrap();
        assert_eq!(after_stale_b1.last_observed_at_ms, 1_700_000_200_000);
        assert_eq!(after_stale_b1.root_hex, fresh_b1.root_hex);

        // Push a fresh tide event at tick 1_700_002_000 and advance to 1_700_002_065:
        // tide_ring has expired (>60s) and B1 is >30m old (fresh_buoys == 0),
        // yet silent_sec == 65 <= 120 so engine must remain Degraded.
        engine.push_tide_event(TideEvent {
            source_kind: TideSourceKind::Gdelt,
            source_id: "gdelt-recent".into(),
            lat: None,
            lon: None,
            fetched_at_ns: 1_700_002_000_000_000_000,
            fragment: TwoCharFragment::new('1', 'a').unwrap(),
        });
        let _ = engine.advance_tick(1_700_002_000, [0u8; 32]);
        let tick_degraded = engine.advance_tick(1_700_002_065, [0u8; 32]);
        assert_eq!(tick_degraded.health_status, EntropyHealth::Degraded);

        // Now B2 (previously unseen) delivers stale telemetry from 1_700_000_000s (2065s old);
        // last_any_input_tick must remain monotonically at 1_700_002_000 and NOT trigger false Halted.
        engine.upsert_buoy_telemetry(BuoyTelemetry {
            buoy_id: "B2".into(),
            observed_at_ms: 1_700_000_000_000,
            wave_height_m: Some(1.0),
            dominant_period_s: Some(5.0),
            tide_level_m: None,
            pressure_hpa: Some(1010.0),
            wind_speed_mps: Some(3.0),
            temperature_c: Some(18.0),
            raw_payload_bytes: b"stale-b2".to_vec(),
        });
        let tick_still_degraded = engine.advance_tick(1_700_002_066, [0u8; 32]);
        assert_eq!(tick_still_degraded.health_status, EntropyHealth::Degraded);
    }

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
            buoy_id: "NDBC-46059".into(),
            observed_at_ms: 9_000,
            wave_height_m: Some(1.0),
            dominant_period_s: None,
            tide_level_m: None,
            pressure_hpa: None,
            wind_speed_mps: None,
            temperature_c: None,
            raw_payload_bytes: b"stale".to_vec(),
        };
        assert!(!engine.register_or_update_buoy(origin, stale));
        assert_eq!(engine.buoy_states()[0].last_observed_at_ms, 10_000);
    }

    #[test]
    fn dynamic_buoy_registration_enforces_max_dynamic_buoys_cap() {
        assert_eq!(MAX_DYNAMIC_BUOYS, 2048);
        let mut engine = WaveEngine::new(vec![]);

        for i in 0..MAX_DYNAMIC_BUOYS {
            let id = format!("BUOY-{i:04}");
            let origin = BuoyOrigin {
                buoy_id: id.clone(),
                name: format!("Buoy {i}"),
                source_kind: BuoySourceKind::NoaaNdbc,
                lat: 10.0 + (i as f64) * 0.001,
                lon: -100.0,
            };
            let telemetry = BuoyTelemetry {
                buoy_id: id,
                observed_at_ms: 10_000,
                wave_height_m: Some(1.5),
                dominant_period_s: Some(9.0),
                tide_level_m: None,
                pressure_hpa: Some(1013.0),
                wind_speed_mps: Some(4.0),
                temperature_c: Some(20.0),
                raw_payload_bytes: format!("payload-{i}").into_bytes(),
            };
            assert!(
                engine.register_or_update_buoy(origin, telemetry),
                "buoy {i} below cap should be accepted"
            );
        }
        assert_eq!(engine.buoy_states().len(), MAX_DYNAMIC_BUOYS);

        // 2,049th distinct buoy must be rejected
        let overflow_origin = BuoyOrigin {
            buoy_id: "BUOY-OVERFLOW".into(),
            name: "Overflow Buoy".into(),
            source_kind: BuoySourceKind::OpenMeteo,
            lat: 25.0,
            lon: -80.0,
        };
        let overflow_telemetry = BuoyTelemetry {
            buoy_id: "BUOY-OVERFLOW".into(),
            observed_at_ms: 20_000,
            wave_height_m: Some(2.0),
            dominant_period_s: Some(10.0),
            tide_level_m: None,
            pressure_hpa: Some(1012.0),
            wind_speed_mps: Some(5.0),
            temperature_c: Some(22.0),
            raw_payload_bytes: b"overflow".to_vec(),
        };
        assert!(!engine.register_or_update_buoy(overflow_origin, overflow_telemetry));
        assert_eq!(engine.buoy_states().len(), MAX_DYNAMIC_BUOYS);

        // Updating an already-registered buoy at capacity must still succeed
        let existing_origin = BuoyOrigin {
            buoy_id: "BUOY-0000".into(),
            name: "Buoy 0".into(),
            source_kind: BuoySourceKind::NoaaNdbc,
            lat: 10.0,
            lon: -100.0,
        };
        let existing_update = BuoyTelemetry {
            buoy_id: "BUOY-0000".into(),
            observed_at_ms: 25_000,
            wave_height_m: Some(3.0),
            dominant_period_s: Some(12.0),
            tide_level_m: None,
            pressure_hpa: Some(1010.0),
            wind_speed_mps: Some(8.0),
            temperature_c: Some(21.0),
            raw_payload_bytes: b"updated-0".to_vec(),
        };
        assert!(engine.register_or_update_buoy(existing_origin, existing_update));
        let updated = engine
            .buoy_states()
            .into_iter()
            .find(|b| b.buoy_id == "BUOY-0000")
            .unwrap();
        assert_eq!(updated.last_observed_at_ms, 25_000);
    }

    #[test]
    fn dynamic_buoy_registration_rejects_invalid_ids_coords_and_non_increasing_timestamps() {
        let mut engine = WaveEngine::new(vec![]);

        let make_origin = |id: &str, lat: f64, lon: f64| BuoyOrigin {
            buoy_id: id.into(),
            name: format!("Name-{id}"),
            source_kind: BuoySourceKind::NoaaNdbc,
            lat,
            lon,
        };
        let make_telemetry = |id: &str, observed_at_ms: i64, payload: &[u8]| BuoyTelemetry {
            buoy_id: id.into(),
            observed_at_ms,
            wave_height_m: Some(1.2),
            dominant_period_s: Some(7.0),
            tide_level_m: None,
            pressure_hpa: Some(1013.0),
            wind_speed_mps: Some(4.0),
            temperature_c: Some(19.0),
            raw_payload_bytes: payload.to_vec(),
        };

        // Empty and whitespace-only buoy_id must be rejected without inserting
        assert!(!engine.register_or_update_buoy(
            make_origin("", 20.0, -100.0),
            make_telemetry("", 10_000, b"empty")
        ));
        assert!(!engine.register_or_update_buoy(
            make_origin("   \t ", 20.0, -100.0),
            make_telemetry("   \t ", 10_000, b"whitespace")
        ));
        assert_eq!(engine.buoy_states().len(), 0);

        // Mismatched origin.buoy_id != telemetry.buoy_id must be rejected without inserting
        assert!(!engine.register_or_update_buoy(
            make_origin("BUOY-A", 20.0, -100.0),
            make_telemetry("BUOY-B", 10_000, b"mismatch")
        ));
        assert_eq!(engine.buoy_states().len(), 0);

        // Zero and negative observed_at_ms must be rejected without leaking a slot
        assert!(!engine.register_or_update_buoy(
            make_origin("BUOY-ZERO", 20.0, -100.0),
            make_telemetry("BUOY-ZERO", 0, b"zero")
        ));
        assert!(!engine.register_or_update_buoy(
            make_origin("BUOY-NEG", 20.0, -100.0),
            make_telemetry("BUOY-NEG", -500, b"neg")
        ));
        assert_eq!(engine.buoy_states().len(), 0);

        // Invalid lat/lon (NaN, out-of-range lat 95.0, out-of-range lon -185.0) must be rejected without inserting
        assert!(!engine.register_or_update_buoy(
            make_origin("BUOY-NAN", f64::NAN, -100.0),
            make_telemetry("BUOY-NAN", 10_000, b"nan-lat")
        ));
        assert!(!engine.register_or_update_buoy(
            make_origin("BUOY-LAT", 95.0, -100.0),
            make_telemetry("BUOY-LAT", 10_000, b"bad-lat")
        ));
        assert!(!engine.register_or_update_buoy(
            make_origin("BUOY-LON", 20.0, -185.0),
            make_telemetry("BUOY-LON", 10_000, b"bad-lon")
        ));
        assert_eq!(engine.buoy_states().len(), 0);

        // Valid registration followed by duplicate equal observed_at_ms must return false and preserve root_hex
        let origin = make_origin("BUOY-VALID", 20.0, -100.0);
        assert!(engine.register_or_update_buoy(
            origin.clone(),
            make_telemetry("BUOY-VALID", 10_000, b"initial")
        ));
        assert_eq!(engine.buoy_states().len(), 1);
        let initial_root = engine.buoy_states()[0].root_hex.clone();

        assert!(!engine.register_or_update_buoy(
            origin,
            make_telemetry("BUOY-VALID", 10_000, b"duplicate-timestamp")
        ));
        assert_eq!(engine.buoy_states()[0].root_hex, initial_root);
        assert_eq!(engine.buoy_states()[0].last_observed_at_ms, 10_000);
    }

    #[test]
    fn dynamic_buoy_registration_evicts_stalest_dynamic_usgs_without_evicting_seeded_buoys() {
        let seeded = vec![
            BuoyOrigin { buoy_id: "NDBC-46026".into(), name: "SF".into(), source_kind: BuoySourceKind::NoaaNdbc, lat: 37.755, lon: -122.839 },
            BuoyOrigin { buoy_id: "NDBC-42001".into(), name: "Gulf".into(), source_kind: BuoySourceKind::NoaaNdbc, lat: 25.926, lon: -89.662 },
            BuoyOrigin { buoy_id: "NDBC-41009".into(), name: "Canaveral".into(), source_kind: BuoySourceKind::NoaaNdbc, lat: 28.508, lon: -80.185 },
            BuoyOrigin { buoy_id: "COOPS-9414290".into(), name: "Golden Gate".into(), source_kind: BuoySourceKind::NoaaCoOps, lat: 37.806, lon: -122.465 },
            BuoyOrigin { buoy_id: "METEO-GDL".into(), name: "GDL".into(), source_kind: BuoySourceKind::OpenMeteo, lat: 20.6597, lon: -103.3496 },
            BuoyOrigin { buoy_id: "METEO-TOKYO".into(), name: "Tokyo".into(), source_kind: BuoySourceKind::OpenMeteo, lat: 35.6762, lon: 139.6503 },
            BuoyOrigin { buoy_id: "METEO-MADRID".into(), name: "Madrid".into(), source_kind: BuoySourceKind::OpenMeteo, lat: 40.4168, lon: -3.7038 },
            BuoyOrigin { buoy_id: "USGS-RING-FIRE".into(), name: "Circum-Pacific Seismic Anchor".into(), source_kind: BuoySourceKind::UsgsSeismic, lat: 19.4326, lon: -99.1332 },
        ];
        let seeded_ids: Vec<String> = seeded.iter().map(|b| b.buoy_id.clone()).collect();
        let mut engine = WaveEngine::new(seeded);

        let dynamic_usgs_count = MAX_DYNAMIC_BUOYS - seeded_ids.len();
        for i in 0..dynamic_usgs_count {
            let id = format!("USGS-DYN-{i:04}");
            let origin = BuoyOrigin {
                buoy_id: id.clone(),
                name: format!("Quake {i}"),
                source_kind: BuoySourceKind::UsgsSeismic,
                lat: 15.0 + (i as f64) * 0.001,
                lon: -100.0,
            };
            let telemetry = BuoyTelemetry {
                buoy_id: id,
                observed_at_ms: 1_000_000 + (i as i64),
                wave_height_m: None,
                dominant_period_s: None,
                tide_level_m: None,
                pressure_hpa: None,
                wind_speed_mps: None,
                temperature_c: None,
                raw_payload_bytes: format!("quake-{i}").into_bytes(),
            };
            assert!(engine.register_or_update_buoy(origin, telemetry));
        }
        assert_eq!(engine.buoy_states().len(), MAX_DYNAMIC_BUOYS);

        // Out-of-order stale quake older than every registered dynamic buoy must be rejected
        assert!(!engine.register_or_update_buoy(
            BuoyOrigin {
                buoy_id: "USGS-STALE-OLD".into(),
                name: "Old Quake".into(),
                source_kind: BuoySourceKind::UsgsSeismic,
                lat: 10.0,
                lon: -90.0,
            },
            BuoyTelemetry {
                buoy_id: "USGS-STALE-OLD".into(),
                observed_at_ms: 500_000,
                wave_height_m: None,
                dominant_period_s: None,
                tide_level_m: None,
                pressure_hpa: None,
                wind_speed_mps: None,
                temperature_c: None,
                raw_payload_bytes: b"stale-quake".to_vec(),
            }
        ));

        // Newer dynamic UsgsSeismic buoy succeeds by evicting stalest non-seeded UsgsSeismic (USGS-DYN-0000)
        assert!(engine.register_or_update_buoy(
            BuoyOrigin {
                buoy_id: "USGS-NEW-1".into(),
                name: "New Quake".into(),
                source_kind: BuoySourceKind::UsgsSeismic,
                lat: 12.0,
                lon: -95.0,
            },
            BuoyTelemetry {
                buoy_id: "USGS-NEW-1".into(),
                observed_at_ms: 1_010_000,
                wave_height_m: None,
                dominant_period_s: None,
                tide_level_m: None,
                pressure_hpa: None,
                wind_speed_mps: None,
                temperature_c: None,
                raw_payload_bytes: b"new-quake-1".to_vec(),
            }
        ));
        assert_eq!(engine.buoy_states().len(), MAX_DYNAMIC_BUOYS);
        assert!(engine.buoy_fragment("USGS-DYN-0000").is_none());
        assert!(engine.buoy_fragment("USGS-NEW-1").is_some());

        // Newer NoaaNdbc station also succeeds by evicting next stalest dynamic UsgsSeismic (USGS-DYN-0001)
        assert!(engine.register_or_update_buoy(
            BuoyOrigin {
                buoy_id: "NDBC-NEW-STATION".into(),
                name: "New NDBC Station".into(),
                source_kind: BuoySourceKind::NoaaNdbc,
                lat: 33.0,
                lon: -120.0,
            },
            BuoyTelemetry {
                buoy_id: "NDBC-NEW-STATION".into(),
                observed_at_ms: 1_020_000,
                wave_height_m: Some(1.8),
                dominant_period_s: Some(9.0),
                tide_level_m: None,
                pressure_hpa: Some(1013.0),
                wind_speed_mps: Some(5.0),
                temperature_c: Some(17.0),
                raw_payload_bytes: b"ndbc-new".to_vec(),
            }
        ));
        assert_eq!(engine.buoy_states().len(), MAX_DYNAMIC_BUOYS);
        assert!(engine.buoy_fragment("USGS-DYN-0001").is_none());
        assert!(engine.buoy_fragment("NDBC-NEW-STATION").is_some());

        // All 8 seeded buoys (including USGS-RING-FIRE) must still be present
        for seeded_id in &seeded_ids {
            assert!(
                engine.buoy_fragment(seeded_id).is_some(),
                "seeded buoy {seeded_id} must never be evicted"
            );
        }

        // Advancing tick > BUOY_FRESH_MS (30 min) prunes expired dynamic UsgsSeismic buoys while preserving seeded & NDBC
        let future_tick_sec = (1_020_000 + 31 * 60 * 1000) / 1000;
        let tick_out = engine.advance_tick(future_tick_sec, [0u8; 32]);
        assert_eq!(tick_out.buoys.len(), seeded_ids.len() + 1);
        assert!(engine.buoy_fragment("NDBC-NEW-STATION").is_some());
        for seeded_id in &seeded_ids {
            assert!(
                engine.buoy_fragment(seeded_id).is_some(),
                "seeded buoy {seeded_id} must survive tick expiry pruning"
            );
        }
    }

    #[test]
    fn basin_runtime_collapses_burst_to_single_leaf_per_tick_and_computes_observed_hz() {
        assert_eq!(MAX_ACTIVE_BASINS, 512);

        let make_pulse = |i: i64| BasinPulseInput {
            basin_id: "river:public-global".into(),
            display_name: "Global Public River".into(),
            kind: WaterBodyKind::River,
            expected_hz: 1.0,
            approx_city: Some("Guadalajara".into()),
            approx_country: Some("MX".into()),
            approx_lat: Some(20.7),
            approx_lon: Some(-103.3),
            leaf_digest: [u8::try_from(i % 250).unwrap_or(0); 32],
            fragment: TwoCharFragment::new(
                char::from(b'0' + ((i % 10) as u8)),
                char::from(b'a' + (((i / 10) % 6) as u8)),
            )
            .unwrap(),
            occurred_at_ms: 1_700_000_000_000 + i,
        };

        let mut engine_a = WaveEngine::new(sample_buoys());
        let mut engine_b = WaveEngine::new(sample_buoys());
        for i in 0..50_i64 {
            engine_a.push_basin_pulse(make_pulse(i));
            engine_b.push_basin_pulse(make_pulse(i));
        }

        assert_eq!(engine_a.active_basins_len(), 1);
        let tick_a = engine_a.advance_tick(1_700_000_001, [7u8; 32]);
        let tick_b = engine_b.advance_tick(1_700_000_001, [7u8; 32]);

        assert_eq!(
            tick_a.basins.len(),
            1,
            "50 burst pulses into one basin within one tick must collapse to 1 BasinTickState leaf"
        );
        let basin_a = &tick_a.basins[0];
        let basin_b = &tick_b.basins[0];
        assert_eq!(basin_a.basin_id, "river:public-global");
        assert!(
            basin_a.observed_hz >= 1.0,
            "observed_hz must be >= 1.0 for 50 pulses in 1 tick, got {}",
            basin_a.observed_hz
        );
        assert_eq!(basin_a.current_fragment, basin_b.current_fragment);
        assert_eq!(basin_a.leaf_hash_hex, basin_b.leaf_hash_hex);
    }

    #[test]
    fn basin_pulse_ignores_negative_and_clamps_far_future_so_expiry_works() {
        let mut engine = WaveEngine::new(sample_buoys());
        let base_tick = 1_700_000_000_i64;
        let _ = engine.advance_tick(base_tick, [1u8; 32]);

        // Negative occurred_at_ms must be ignored
        engine.push_basin_pulse(BasinPulseInput {
            basin_id: "river:negative-ts".into(),
            display_name: "Negative TS River".into(),
            kind: WaterBodyKind::River,
            expected_hz: 1.0,
            approx_city: None,
            approx_country: None,
            approx_lat: None,
            approx_lon: None,
            leaf_digest: [0x11_u8; 32],
            fragment: TwoCharFragment::new('1', 'a').unwrap(),
            occurred_at_ms: -5_000,
        });
        assert_eq!(engine.active_basins_len(), 0);

        // Malicious i64::MAX occurred_at_ms must be clamped to last_tick*1000 + 60_000
        engine.push_basin_pulse(BasinPulseInput {
            basin_id: "river:pinned-attempt".into(),
            display_name: "Pinned Attempt".into(),
            kind: WaterBodyKind::River,
            expected_hz: 1.0,
            approx_city: None,
            approx_country: None,
            approx_lat: None,
            approx_lon: None,
            leaf_digest: [0x22_u8; 32],
            fragment: TwoCharFragment::new('2', 'b').unwrap(),
            occurred_at_ms: i64::MAX,
        });
        assert_eq!(engine.active_basins_len(), 1);

        let tick1 = engine.advance_tick(base_tick + 1, [2u8; 32]);
        assert_eq!(tick1.basins.len(), 1);
        assert!(
            tick1.basins[0].last_event_at_ms <= base_tick * 1000 + 60_000,
            "last_event_at_ms must be clamped within +60s of last_tick, got {}",
            tick1.basins[0].last_event_at_ms
        );

        // Once 60s window passes past clamped timestamp, observed_hz returns to 0.0
        let tick_after_window = engine.advance_tick(base_tick + 122, [3u8; 32]);
        assert_eq!(tick_after_window.basins.len(), 1);
        assert!(
            (tick_after_window.basins[0].observed_hz - 0.0).abs() < 1e-12,
            "observed_hz must drop to 0.0 after rate window passes, got {}",
            tick_after_window.basins[0].observed_hz
        );

        // After 301s past the clamped timestamp (base_tick + 60 + 301), basin must expire cleanly
        let tick_expired = engine.advance_tick(base_tick + 361, [4u8; 32]);
        assert!(
            tick_expired.basins.is_empty(),
            "basin must expire after 301s idle retention even after i64::MAX pulse"
        );
        assert_eq!(engine.active_basins_len(), 0);
    }
}
