pub mod catalog;
pub mod mcp_adapter;
pub mod mmdb;
pub mod queues;
pub mod relay;
pub mod ring_stream;
pub mod routes;
pub mod state;
pub mod storage;
pub mod ticker;

pub use routes::build_router;

#[cfg(test)]
mod part1_tests {
    use crate::state::{sha256_hex, AppConfig, AppState, ForgeSession};
    use crate::storage::PublicStore;
    use crate::ticker::{run_single_tick, spawn_tick_loop};
    use digitalterrakey_crypto::verify_public_pulse;
    use digitalterrakey_domain::*;
    use digitalterrakey_ingestors::IngestMessage;
    use std::collections::HashSet;
    use std::time::Duration;

    #[tokio::test]
    async fn public_store_initializes_tables_and_tick_persists_chained_signed_pulses() {
        let cfg = AppConfig::in_memory_for_test();
        let state = AppState::new(cfg).unwrap();

        let versions = state.store.lock().await.list_architect_versions().unwrap();
        assert_eq!(versions.len(), 1);
        assert_eq!(versions[0].version, ARCHITECT_VERSION);

        let msg1 = run_single_tick(&state, 1_700_000_001).await;
        verify_public_pulse(&msg1.pulse, &state.signer.public_key_hex()).unwrap();

        let (stored1, leaves1) = state
            .store
            .lock()
            .await
            .get_pulse_and_leaves(1_700_000_001)
            .unwrap()
            .expect("pulse 1 persisted");
        assert_eq!(stored1, msg1.pulse);
        verify_public_pulse(&stored1, &state.signer.public_key_hex()).unwrap();
        assert!(!leaves1.is_empty());

        let msg2 = run_single_tick(&state, 1_700_000_002).await;
        assert_eq!(msg2.pulse.prev_pulse_hash, msg1.pulse.pulse_hash);
        let latest = state
            .store
            .lock()
            .await
            .get_latest_pulse()
            .unwrap()
            .expect("latest pulse exists");
        assert_eq!(latest, msg2.pulse);
        verify_public_pulse(&latest, &state.signer.public_key_hex()).unwrap();
    }

    #[test]
    fn fish_consumption_master_and_age_precedence_persist_lineage_and_diet() {
        let store = PublicStore::open(":memory:").unwrap();
        let older_non_master = "1".repeat(64);
        let younger_master = "2".repeat(64);
        let middle_non_master = "3".repeat(64);

        let frag_a = TwoCharFragment::new('1', 'a').unwrap();
        let frag_b = TwoCharFragment::new('2', 'b').unwrap();
        let frag_c = TwoCharFragment::new('3', 'c').unwrap();

        store
            .upsert_fish_birth_or_heartbeat(&BioPulseTickEvent {
                fish_id: older_non_master.clone(),
                event_kind: FaceCheckEventKind::Birth,
                identity_tier: IdentityTier::BiometricOnly,
                is_master: false,
                consumed_fish_id: None,
                peer_is_master: None,
                peer_born_at_ms: None,
                fragment: frag_a.clone(),
                coarse_region: None,
                occurred_at_ms: 1_000,
            })
            .unwrap();
        store
            .record_bio_snapshot_receipt(&BioSnapshotReceipt {
                receipt_id: "r-old-1".into(),
                fish_id: older_non_master.clone(),
                event_kind: FaceCheckEventKind::Birth,
                identity_tier: IdentityTier::BiometricOnly,
                extracted_fragment: frag_a.clone(),
                tick_unix_sec: 1,
                pulse_hash: "p1".into(),
                occurred_at_ms: 1_000,
            })
            .unwrap();

        store
            .upsert_fish_birth_or_heartbeat(&BioPulseTickEvent {
                fish_id: middle_non_master.clone(),
                event_kind: FaceCheckEventKind::Birth,
                identity_tier: IdentityTier::Unverified,
                is_master: false,
                consumed_fish_id: None,
                peer_is_master: None,
                peer_born_at_ms: None,
                fragment: frag_b.clone(),
                coarse_region: None,
                occurred_at_ms: 2_000,
            })
            .unwrap();
        store
            .record_bio_snapshot_receipt(&BioSnapshotReceipt {
                receipt_id: "r-mid-1".into(),
                fish_id: middle_non_master.clone(),
                event_kind: FaceCheckEventKind::Birth,
                identity_tier: IdentityTier::Unverified,
                extracted_fragment: frag_b,
                tick_unix_sec: 2,
                pulse_hash: "p2".into(),
                occurred_at_ms: 2_000,
            })
            .unwrap();

        // Both non-master: older (born 1_000) beats middle (born 2_000) by AgePrecedence
        let eat_age = store
            .apply_fish_consumption(
                &BioPulseTickEvent {
                    fish_id: middle_non_master.clone(),
                    event_kind: FaceCheckEventKind::Consume,
                    identity_tier: IdentityTier::Unverified,
                    is_master: false,
                    consumed_fish_id: Some(older_non_master.clone()),
                    peer_is_master: Some(false),
                    peer_born_at_ms: Some(1_000),
                    fragment: frag_a,
                    coarse_region: None,
                    occurred_at_ms: 3_000,
                },
                3,
                "p3",
            )
            .unwrap()
            .expect("consumption recorded");
        assert_eq!(eat_age.winner_fish_id, older_non_master);
        assert_eq!(eat_age.consumed_fish_id, middle_non_master);
        assert_eq!(eat_age.win_reason, FishWinReason::AgePrecedence);

        // Younger Master (born 10_000) consumes older_non_master -> MasterPrecedence wins!
        // Prior absorption of middle_non_master is also re-pointed to younger_master.
        store
            .record_bio_snapshot_receipt(&BioSnapshotReceipt {
                receipt_id: "r-master-1".into(),
                fish_id: younger_master.clone(),
                event_kind: FaceCheckEventKind::Consume,
                identity_tier: IdentityTier::KycIdVerified,
                extracted_fragment: frag_c.clone(),
                tick_unix_sec: 10,
                pulse_hash: "p10".into(),
                occurred_at_ms: 10_000,
            })
            .unwrap();
        let eat_master = store
            .apply_fish_consumption(
                &BioPulseTickEvent {
                    fish_id: younger_master.clone(),
                    event_kind: FaceCheckEventKind::Consume,
                    identity_tier: IdentityTier::KycIdVerified,
                    is_master: true,
                    consumed_fish_id: Some(older_non_master.clone()),
                    peer_is_master: Some(false),
                    peer_born_at_ms: Some(1_000),
                    fragment: frag_c,
                    coarse_region: None,
                    occurred_at_ms: 10_000,
                },
                10,
                "p10",
            )
            .unwrap()
            .expect("master consumption recorded");
        assert_eq!(eat_master.winner_fish_id, younger_master);
        assert_eq!(eat_master.consumed_fish_id, older_non_master);
        assert_eq!(eat_master.win_reason, FishWinReason::MasterPrecedence);

        let profile = store
            .get_fish_profile(&middle_non_master, FishDietWindow::Hour, 15_000, None, None)
            .unwrap()
            .expect("profile resolved");
        assert_eq!(profile.fish_id, younger_master);
        assert_eq!(
            profile.resolved_from_fish_id.as_deref(),
            Some(middle_non_master.as_str())
        );
        assert!(profile.is_master);
        assert_eq!(profile.identity_tier, IdentityTier::KycIdVerified);
        assert_eq!(profile.consumed_fish.len(), 2);
        assert_eq!(profile.diet.total_verifications, 3);

        let kyc_only = store
            .list_fish_snapshots(
                &younger_master,
                Some(5_000),
                Some(15_000),
                Some(IdentityTier::KycIdVerified),
            )
            .unwrap();
        assert_eq!(kyc_only.len(), 1);
        assert_eq!(kyc_only[0].receipt_id, "r-master-1");
    }

    #[test]
    fn lighthouse_arrivals_persist_update_fragment_and_order_descending() {
        let store = PublicStore::open(":memory:").unwrap();
        let lh = Lighthouse {
            lighthouse_id: "LH-MXZLO".into(),
            name: "Manzanillo".into(),
            port_unlocode: "MXZLO".into(),
            country_code: "MX".into(),
            customs_authority: "ANAM/VUCEM".into(),
            lat: 19.0544,
            lon: -104.3188,
            range_km: 120.0,
            last_fragment: TwoCharFragment::new('0', 'a').unwrap(),
            updated_at_ms: 0,
        };
        store.upsert_lighthouse(&lh).unwrap();

        let ev1 = LighthouseDropEvent {
            arrival_id: "arr-1".into(),
            lighthouse_id: "LH-MXZLO".into(),
            port_unlocode: "MXZLO".into(),
            lat: 19.0544,
            lon: -104.3188,
            vessel_ref: "MMSI-111".into(),
            drop_kind: MaritimeDropKind::VesselArrival,
            customs_ref_hash: None,
            payload_digest_hex: "aa".repeat(32),
            fragment: TwoCharFragment::new('4', 'd').unwrap(),
            docked_at_ms: 1_000,
        };
        let ev2 = LighthouseDropEvent {
            arrival_id: "arr-2".into(),
            lighthouse_id: "LH-MXZLO".into(),
            port_unlocode: "MXZLO".into(),
            lat: 19.0544,
            lon: -104.3188,
            vessel_ref: "MMSI-222".into(),
            drop_kind: MaritimeDropKind::CustomsClearance,
            customs_ref_hash: Some("bb".repeat(16)),
            payload_digest_hex: "cc".repeat(32),
            fragment: TwoCharFragment::new('9', 'f').unwrap(),
            docked_at_ms: 2_500,
        };
        store.record_vessel_arrival(&ev1).unwrap();
        store.record_vessel_arrival(&ev2).unwrap();

        let updated_lh = store.get_lighthouse("LH-MXZLO").unwrap().unwrap();
        assert_eq!(updated_lh.last_fragment.as_str(), "9f");
        assert_eq!(updated_lh.updated_at_ms, 2_500);

        let arrivals = store.list_lighthouse_arrivals("LH-MXZLO", 1).unwrap();
        assert_eq!(arrivals.len(), 1);
        assert_eq!(arrivals[0].arrival_id, "arr-2");

        let all_arrivals = store.list_lighthouse_arrivals("LH-MXZLO", 10).unwrap();
        assert_eq!(all_arrivals.len(), 2);
        assert_eq!(all_arrivals[0].arrival_id, "arr-2");
        assert_eq!(all_arrivals[1].arrival_id, "arr-1");
    }

    #[test]
    fn kraken_alerts_and_ping_currents_persist_and_filter_accurately() {
        let store = PublicStore::open(":memory:").unwrap();

        let real_high = KrakenAlert {
            alert_id: "krk-real-1".into(),
            kind: KrakenKind::HoneypotTrip,
            severity: AlertSeverity::High,
            is_simulation: false,
            region_name: "MX-West".into(),
            lat: 20.66,
            lon: -103.35,
            radius_km: 150.0,
            summary: "SSH brute force".into(),
            fragment: TwoCharFragment::new('3', 'b').unwrap(),
            detected_at_ms: 1_000,
        };
        let sim_crit = KrakenAlert {
            alert_id: "krk-sim-1".into(),
            kind: KrakenKind::SimulatedKraken,
            severity: AlertSeverity::Critical,
            is_simulation: true,
            region_name: "Atlantic".into(),
            lat: 45.0,
            lon: -30.0,
            radius_km: 1200.0,
            summary: "Drill".into(),
            fragment: TwoCharFragment::new('8', 'e').unwrap(),
            detected_at_ms: 2_000,
        };
        store.record_kraken_alert(&real_high).unwrap();
        store.record_kraken_alert(&sim_crit).unwrap();

        let real_only = store.list_kraken_alerts(None, false).unwrap();
        assert_eq!(real_only.len(), 1);
        assert_eq!(real_only[0].alert_id, "krk-real-1");

        let with_sim = store.list_kraken_alerts(None, true).unwrap();
        assert_eq!(with_sim.len(), 2);
        assert_eq!(with_sim[0].alert_id, "krk-sim-1");

        let crit_only = store
            .list_kraken_alerts(Some(AlertSeverity::Critical), true)
            .unwrap();
        assert_eq!(crit_only.len(), 1);
        assert_eq!(crit_only[0].alert_id, "krk-sim-1");

        let pc_fast = PingCurrent {
            target_id: "PING-CLOUDFLARE".into(),
            org_group: "Cloudflare".into(),
            url: "https://1.1.1.1".into(),
            lat: 37.78,
            lon: -122.39,
            is_up: true,
            rtt_ms: 12.5,
            tide_height_index: 0.125,
            current_knots: 0.5,
            fragment: TwoCharFragment::new('1', 'a').unwrap(),
            probed_at_ms: 1_000,
        };
        let pc_slow = PingCurrent {
            target_id: "PING-MICROSOFT".into(),
            org_group: "Microsoft".into(),
            url: "https://www.microsoft.com".into(),
            lat: 47.64,
            lon: -122.14,
            is_up: true,
            rtt_ms: 85.0,
            tide_height_index: 0.85,
            current_knots: 3.4,
            fragment: TwoCharFragment::new('2', 'c').unwrap(),
            probed_at_ms: 1_100,
        };
        store.upsert_ping_current(&pc_fast).unwrap();
        store.upsert_ping_current(&pc_slow).unwrap();

        let pc_fast_updated = PingCurrent {
            rtt_ms: 150.0,
            is_up: false,
            fragment: TwoCharFragment::new('9', 'd').unwrap(),
            probed_at_ms: 2_000,
            ..pc_fast
        };
        store.upsert_ping_current(&pc_fast_updated).unwrap();

        let currents = store.list_ping_currents().unwrap();
        assert_eq!(currents.len(), 2);
        assert_eq!(currents[0].target_id, "PING-CLOUDFLARE");
        assert!(!currents[0].is_up);
        assert_eq!(currents[0].fragment.as_str(), "9d");
        assert_eq!(currents[1].target_id, "PING-MICROSOFT");
    }

    #[test]
    fn api_keys_and_geo_accounts_lookup_by_sha256_and_never_store_raw_secrets() {
        let store = PublicStore::open(":memory:").unwrap();
        let raw_key = "dtk_live_super_secret_token_xyz";
        let key_hash = sha256_hex(raw_key);
        let scopes = vec!["heatmap_insights".to_string(), "keys".to_string()];

        store
            .insert_api_key_hash("key-1", "VallartaAnalytics", &key_hash, &scopes, 1_000)
            .unwrap();
        assert_eq!(store.find_api_key_scopes(&key_hash).unwrap(), Some(scopes));
        assert_eq!(
            store.find_api_key_scopes(&sha256_hex("wrong-key")).unwrap(),
            None
        );

        let raw_acct_key = "acct-secret-xyz";
        let acct_hash = sha256_hex(raw_acct_key);
        store
            .upsert_geographic_account("acct-gdl", "GDL Cam", 20.66, -103.35, &acct_hash)
            .unwrap();
        let found = store
            .find_geographic_account_by_key_hash(&acct_hash)
            .unwrap()
            .expect("account found");
        assert_eq!(found, ("acct-gdl".to_string(), 20.66, -103.35));
        assert!(store
            .find_geographic_account_by_key_hash(&sha256_hex("bad"))
            .unwrap()
            .is_none());

        let audit = store.dump_all_table_text_for_audit().unwrap();
        assert!(!audit.contains(raw_key));
        assert!(!audit.contains(raw_acct_key));
        assert!(audit.contains(&key_hash));
    }

    #[test]
    fn reefs_upsert_creates_niche_signal_only_when_physical_only_and_filters() {
        let store = PublicStore::open(":memory:").unwrap();
        let p_only = store
            .upsert_probed_reef("place-1", "Tacos El Profe", 20.66, -103.35, false, false, 100)
            .unwrap();
        assert_eq!(p_only, PresenceState::PhysicalOnly);

        let p_dig = store
            .upsert_probed_reef("place-2", "Cafe Digital", 20.67, -103.36, true, false, 200)
            .unwrap();
        assert_eq!(p_dig, PresenceState::PhysicalAndDigital);

        let physical_only = store
            .list_reefs(None, None, Some(PresenceState::PhysicalOnly))
            .unwrap();
        assert_eq!(physical_only.len(), 1);
        assert_eq!(physical_only[0].reef_id, "place-1");
        assert_eq!(physical_only[0].opportunity_signals.len(), 1);
        assert_eq!(
            physical_only[0].opportunity_signals[0].category,
            "missing_website"
        );

        let digital = store
            .list_reefs(
                Some(WaterType::Freshwater),
                Some(EcosystemKind::CoralReef),
                Some(PresenceState::PhysicalAndDigital),
            )
            .unwrap();
        assert_eq!(digital.len(), 1);
        assert_eq!(digital[0].reef_id, "place-2");
        assert!(digital[0].opportunity_signals.is_empty());
    }

    #[tokio::test]
    async fn app_state_verifies_api_keys_and_file_store_preserves_state_across_restart() {
        let mut cfg = AppConfig::in_memory_for_test();
        let db_path =
            std::env::temp_dir().join(format!("digitalterrakey-wal-test-{}.db", uuid::Uuid::new_v4()));
        cfg.db_path = db_path.to_string_lossy().into_owned();

        let state = AppState::new(cfg.clone()).unwrap();
        assert!(state.verify_api_key(Some("test-api-key")));
        assert!(!state.verify_api_key(Some("invalid-key")));
        assert!(!state.verify_api_key(None));

        let mut anon_cfg = cfg.clone();
        anon_cfg.allow_anonymous_derive = true;
        anon_cfg.api_key_sha256_hashes = HashSet::new();
        let anon_state = AppState::new(anon_cfg).unwrap();
        assert!(!anon_state.verify_api_key(None));
        assert!(!anon_state.verify_admin_key(None));

        {
            let store = state.store.lock().await;
            store
                .record_vessel_arrival(&LighthouseDropEvent {
                    arrival_id: "arr-restart-1".into(),
                    lighthouse_id: "LH-MXZLO".into(),
                    port_unlocode: "MXZLO".into(),
                    lat: 19.0544,
                    lon: -104.3188,
                    vessel_ref: "MMSI-999".into(),
                    drop_kind: MaritimeDropKind::PortManifest,
                    customs_ref_hash: None,
                    payload_digest_hex: "dd".repeat(32),
                    fragment: TwoCharFragment::new('6', 'c').unwrap(),
                    docked_at_ms: 50_000,
                })
                .unwrap();
        }
        drop(state);

        {
            let conn = rusqlite::Connection::open(&db_path).unwrap();
            let mode: String = conn
                .query_row("PRAGMA journal_mode", [], |r| r.get(0))
                .unwrap();
            assert_eq!(mode.to_lowercase(), "wal");
            let table_count: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'",
                    [],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(table_count, 14);
        }

        let reopened = AppState::new(cfg).unwrap();
        let lh = reopened
            .store
            .lock()
            .await
            .get_lighthouse("LH-MXZLO")
            .unwrap()
            .unwrap();
        assert_eq!(lh.last_fragment.as_str(), "6c");
        assert_eq!(lh.updated_at_ms, 50_000);

        let _ = std::fs::remove_file(&db_path);
        let _ = std::fs::remove_file(format!("{}-wal", db_path.display()));
        let _ = std::fs::remove_file(format!("{}-shm", db_path.display()));
    }

    #[tokio::test]
    async fn forge_session_purge_removes_expired_and_retains_active() {
        fn assert_zeroize_on_drop<T: zeroize::Zeroize + zeroize::ZeroizeOnDrop>() {}
        assert_zeroize_on_drop::<ForgeSession>();

        let mut probe_sess = ForgeSession {
            session_token: "secret-forge-token".into(),
            expires_at_sec: 1_700_000_099,
            picks: vec![],
            max_tier: SecurityTier::T1Orbit,
            last_point: None,
            client_commitments: vec![[0xaa_u8; 32]],
        };
        zeroize::Zeroize::zeroize(&mut probe_sess);
        assert!(probe_sess.session_token.is_empty());
        assert_eq!(probe_sess.expires_at_sec, 0);
        assert!(probe_sess.client_commitments.is_empty());

        let state = AppState::new(AppConfig::in_memory_for_test()).unwrap();
        {
            let mut sessions = state.forge_sessions.lock().await;
            sessions.insert(
                "expired".into(),
                ForgeSession {
                    session_token: "tok-exp".into(),
                    expires_at_sec: 1_700_000_000,
                    picks: vec![],
                    max_tier: SecurityTier::T1Orbit,
                    last_point: None,
                    client_commitments: vec![[1u8; 32]],
                },
            );
            sessions.insert(
                "active".into(),
                ForgeSession {
                    session_token: "tok-act".into(),
                    expires_at_sec: 1_700_000_050,
                    picks: vec![],
                    max_tier: SecurityTier::T2Coastal,
                    last_point: None,
                    client_commitments: vec![],
                },
            );
        }

        let _ = run_single_tick(&state, 1_700_000_010).await;
        let sessions = state.forge_sessions.lock().await;
        assert!(!sessions.contains_key("expired"));
        assert!(sessions.contains_key("active"));
    }

    #[tokio::test]
    async fn tick_loop_processes_all_six_ingest_variants() {
        let state = AppState::new(AppConfig::in_memory_for_test()).unwrap();
        let rx = state.ingest_rx.lock().await.take().unwrap();
        let handle = spawn_tick_loop(state.clone(), rx);
        let mut stream_rx = state.stream_tx.subscribe();

        state
            .ingest_tx
            .send(IngestMessage::Buoy(BuoyTelemetry {
                buoy_id: "NDBC-46026".into(),
                observed_at_ms: 1_700_000_005_000,
                wave_height_m: Some(2.1),
                dominant_period_s: Some(9.0),
                tide_level_m: None,
                pressure_hpa: Some(1015.0),
                wind_speed_mps: Some(6.0),
                temperature_c: Some(18.0),
                raw_payload_bytes: b"buoy-sample".to_vec(),
            }))
            .await
            .unwrap();

        state
            .ingest_tx
            .send(IngestMessage::Tide(TideEvent {
                source_kind: TideSourceKind::Gdelt,
                source_id: "gdelt".into(),
                lat: Some(20.0),
                lon: Some(-103.0),
                fetched_at_ns: 1_700_000_005_000_000_000,
                fragment: TwoCharFragment::new('4', 'a').unwrap(),
            }))
            .await
            .unwrap();

        let fish_id = "f".repeat(64);
        state
            .ingest_tx
            .send(IngestMessage::Bio(BioPulseTickEvent {
                fish_id: fish_id.clone(),
                event_kind: FaceCheckEventKind::Birth,
                identity_tier: IdentityTier::KycIdVerified,
                is_master: true,
                consumed_fish_id: None,
                peer_is_master: None,
                peer_born_at_ms: None,
                fragment: TwoCharFragment::new('5', 'b').unwrap(),
                coarse_region: None,
                occurred_at_ms: 1_700_000_005_000,
            }))
            .await
            .unwrap();

        state
            .ingest_tx
            .send(IngestMessage::Maritime(LighthouseDropEvent {
                arrival_id: "arr-loop-1".into(),
                lighthouse_id: "LH-MXZLO".into(),
                port_unlocode: "MXZLO".into(),
                lat: 19.0544,
                lon: -104.3188,
                vessel_ref: "MMSI-777".into(),
                drop_kind: MaritimeDropKind::AisPosition,
                customs_ref_hash: None,
                payload_digest_hex: "ef".repeat(32),
                fragment: TwoCharFragment::new('7', 'c').unwrap(),
                docked_at_ms: 1_700_000_005_000,
            }))
            .await
            .unwrap();

        state
            .ingest_tx
            .send(IngestMessage::Kraken(KrakenAlert {
                alert_id: "krk-loop-1".into(),
                kind: KrakenKind::DdosSpike,
                severity: AlertSeverity::Medium,
                is_simulation: false,
                region_name: "Pacific".into(),
                lat: 20.0,
                lon: -105.0,
                radius_km: 300.0,
                summary: "Spike".into(),
                fragment: TwoCharFragment::new('2', 'e').unwrap(),
                detected_at_ms: 1_700_000_005_000,
            }))
            .await
            .unwrap();

        state
            .ingest_tx
            .send(IngestMessage::PingCurrent(PingCurrent {
                target_id: "PING-LOOP".into(),
                org_group: "Cloudflare".into(),
                url: "https://1.1.1.1".into(),
                lat: 37.78,
                lon: -122.39,
                is_up: true,
                rtt_ms: 15.0,
                tide_height_index: 0.15,
                current_knots: 0.6,
                fragment: TwoCharFragment::new('8', 'f').unwrap(),
                probed_at_ms: 1_700_000_005_000,
            }))
            .await
            .unwrap();

        let mut total_tides = 0u32;
        let mut total_bios = 0u32;
        let mut total_maritime = 0u32;
        let mut total_krakens = 0usize;
        tokio::time::timeout(Duration::from_secs(4), async {
            while total_tides < 2 || total_bios < 1 || total_maritime < 1 || total_krakens < 1 {
                if let Ok(m) = stream_rx.recv().await {
                    total_tides += m.pulse.tide_count;
                    total_bios += m.pulse.bio_count;
                    total_maritime += m.pulse.maritime_count;
                    total_krakens += m.kraken_alerts.len();
                }
            }
        })
        .await
        .expect("tick loop emits all ingested events");

        handle.abort();

        let store = state.store.lock().await;
        assert_eq!(store.list_ping_currents().unwrap().len(), 1);
        assert_eq!(store.list_lighthouse_arrivals("LH-MXZLO", 10).unwrap().len(), 1);
        assert_eq!(store.list_kraken_alerts(None, true).unwrap().len(), 1);
        assert_eq!(store.list_fish_snapshots(&fish_id, None, None, None).unwrap().len(), 1);
    }

    #[test]
    fn app_config_debug_redacts_secrets_and_drop_zeroizes_memory() {
        let cfg = AppConfig::from_lookup(|k| match k {
            "DIGITALTERRAKEY_API_KEYS" => Some("raw-api-key".into()),
            "DIGITALTERRAKEY_ADMIN_KEY" => Some("super-admin-secret".into()),
            "DIGITALTERRAKEY_FACECHECK_SECRETS" => Some("fc1:fc-secret-val".into()),
            "DIGITALTERRAKEY_BEACON_SEED_HEX" => Some("ab".repeat(32)),
            _ => None,
        })
        .unwrap();
        assert_eq!(
            cfg.admin_key_sha256.as_deref(),
            Some(sha256_hex("super-admin-secret").as_str())
        );

        let dbg_out = format!("{cfg:?}");
        assert!(dbg_out.contains("[REDACTED]"));
        assert!(!dbg_out.contains("abababab"));
        assert!(!dbg_out.contains("fc-secret-val"));
        assert!(!dbg_out.contains(&sha256_hex("raw-api-key")));
        assert!(!dbg_out.contains(&sha256_hex("super-admin-secret")));

        drop(cfg);

        // Verify ForgeSession::zeroize clears picks and last_point in addition to token/commitments
        let mut sess = ForgeSession {
            session_token: "tok-123".into(),
            expires_at_sec: 999,
            picks: vec![TwoCharFragment::new('7', 'e').unwrap()],
            max_tier: SecurityTier::T4FaceToFace,
            last_point: Some(SpatialPointZoom::new(20.6597, -103.3496, 25.0).unwrap()),
            client_commitments: vec![[0x55_u8; 32]],
        };
        zeroize::Zeroize::zeroize(&mut sess);
        assert!(sess.session_token.is_empty());
        assert_eq!(sess.expires_at_sec, 0);
        assert!(sess.picks.is_empty());
        assert_eq!(sess.max_tier, SecurityTier::T1Orbit);
        assert!(sess.last_point.is_none());
        assert!(sess.client_commitments.is_empty());
    }

    #[test]
    fn next_monotonic_tick_prevents_ntp_step_back_overwrite() {
        use crate::ticker::next_monotonic_tick;
        assert_eq!(next_monotonic_tick(1_700_000_000, 0), 1_700_000_000);
        assert_eq!(
            next_monotonic_tick(1_700_000_010, 1_700_000_009),
            1_700_000_010
        );
        // NTP step-back or same-second catch-up advances past prev_tick
        assert_eq!(
            next_monotonic_tick(1_700_000_005, 1_700_000_010),
            1_700_000_011
        );
        assert_eq!(
            next_monotonic_tick(1_700_000_010, 1_700_000_010),
            1_700_000_011
        );
    }

    #[tokio::test]
    async fn app_state_enforces_fail_closed_catalog_genesis_and_zero_db_tick_loop_ingest() {
        use crate::catalog::CatalogError;

        let uid = uuid::Uuid::new_v4();
        let cat_path = std::env::temp_dir().join(format!("dtk-app-cat-{uid}.db"));
        let db_path = std::env::temp_dir().join(format!("dtk-app-pub-{uid}.db"));

        let mut cfg = AppConfig::from_lookup(|k| match k {
            "DIGITALTERRAKEY_WORLD_ID" => Some("DTK-W01".into()),
            "DIGITALTERRAKEY_GENESIS_UNIX_SEC" => Some("1796600000".into()),
            "DIGITALTERRAKEY_CATALOG_PATH" => Some(cat_path.to_string_lossy().into_owned()),
            "DIGITALTERRAKEY_DB_PATH" => Some(db_path.to_string_lossy().into_owned()),
            "DIGITALTERRAKEY_BEACON_SEED_HEX" => Some("11".repeat(32)),
            "DIGITALTERRAKEY_ENABLE_LIVE_INGESTORS" => Some("false".into()),
            _ => None,
        })
        .unwrap();
        assert!(!cfg.archive_pulses_to_sqlite);
        assert_eq!(cfg.world_id, "DTK-W01");
        assert_eq!(cfg.genesis_unix_sec, 1_796_600_000);

        let state = AppState::new(cfg.clone()).unwrap();
        let rx = state.ingest_rx.lock().await.take().unwrap();
        let handle = spawn_tick_loop(state.clone(), rx);
        let mut stream_rx = state.stream_tx.subscribe();

        state
            .ingest_tx
            .send(IngestMessage::BuoyOriginAndTelemetry(
                BuoyOrigin {
                    buoy_id: "NDBC-46059".into(),
                    name: "California Offshore".into(),
                    source_kind: BuoySourceKind::NoaaNdbc,
                    lat: 38.05,
                    lon: -129.97,
                },
                BuoyTelemetry {
                    buoy_id: "NDBC-46059".into(),
                    observed_at_ms: 1_796_600_005_000,
                    wave_height_m: Some(2.4),
                    dominant_period_s: Some(11.0),
                    tide_level_m: None,
                    pressure_hpa: Some(1014.0),
                    wind_speed_mps: Some(5.0),
                    temperature_c: Some(15.0),
                    raw_payload_bytes: b"ndbc-46059".to_vec(),
                },
            ))
            .await
            .unwrap();

        tokio::time::timeout(Duration::from_secs(4), async {
            loop {
                if let Ok(m) = stream_rx.recv().await {
                    if m.buoys.iter().any(|b| b.buoy_id == "NDBC-46059") {
                        break;
                    }
                }
            }
        })
        .await
        .expect("tick loop emits registered dynamic buoy");
        handle.abort();

        {
            let ring = state.ring.read().await;
            assert!(ring.retained_pulse_count() >= 1);
            let env = ring.latest_envelope().unwrap();
            assert!(env.delta.active_buoys_count >= 9);
        }
        assert!(state.store.lock().await.get_latest_pulse().unwrap().is_none());
        drop(state);

        // Reopening with mismatched beacon seed MUST fail closed with BeaconKeyMismatch
        cfg.beacon_seed = [0x22_u8; 32];
        let mismatch = AppState::new(cfg.clone());
        assert!(matches!(mismatch, Err(CatalogError::BeaconKeyMismatch { .. })));

        // Reopening with matching seed but mismatched world_id MUST also fail closed
        cfg.beacon_seed = [0x11_u8; 32];
        cfg.world_id = "DTK-W99".into();
        let world_mismatch = AppState::new(cfg);
        assert!(matches!(
            world_mismatch,
            Err(CatalogError::BeaconKeyMismatch { .. })
        ));

        for p in [&cat_path, &db_path] {
            let _ = std::fs::remove_file(p);
            let _ = std::fs::remove_file(format!("{}-wal", p.display()));
            let _ = std::fs::remove_file(format!("{}-shm", p.display()));
        }
    }
}
