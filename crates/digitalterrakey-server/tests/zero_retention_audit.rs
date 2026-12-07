use axum::body::Body;
use axum::http::{Request, StatusCode};
use digitalterrakey_domain::{DerivedKeyEnvelope, IssuedApiKeyResponse, SecurityTier};
use digitalterrakey_server::build_router;
use digitalterrakey_server::state::{sha256_hex, AppConfig, AppState};
use digitalterrakey_server::ticker::run_single_tick;
use serde_json::Value;
use tower::ServiceExt;

#[tokio::test]
async fn sqlite_never_retains_private_keys_commitments_api_keys_or_user_coordinates() {
    let state = AppState::new(AppConfig::in_memory_for_test()).unwrap();
    let _ = run_single_tick(&state, 1_700_000_100).await;
    let app = build_router(state.clone());

    let sentinel_commitment = "deadbeefcafe0123456789abcdef0123456789abcdef0123456789abcdef9999";
    let sentinel_lat = 17.1234567_f64;
    let sentinel_lon = -96.7654321_f64;

    let mut emitted_secrets: Vec<String> = Vec::new();
    for (zoom, fmt, expected_tier) in [
        (3.5, "raw_seed", SecurityTier::T1Orbit),
        (10.5, "bip39", SecurityTier::T2Coastal),
        (16.5, "ed25519", SecurityTier::T3Reef),
        (27.5, "raw_seed", SecurityTier::T4FaceToFace),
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
        let bytes = axum::body::to_bytes(resp.into_body(), 1024 * 1024)
            .await
            .unwrap();
        let env: DerivedKeyEnvelope = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(env.security_tier, expected_tier);
        assert!(!env.secret_material.is_empty());
        emitted_secrets.push(env.secret_material);
    }

    // Also run an interactive forge session with sentinel coordinates and verify cleanup
    let sess_resp = app
        .clone()
        .oneshot(
            Request::post("/v1/forge/session")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(sess_resp.status(), StatusCode::CREATED);
    let sess_bytes = axum::body::to_bytes(sess_resp.into_body(), 65536)
        .await
        .unwrap();
    let sess_json: Value = serde_json::from_slice(&sess_bytes).unwrap();
    let sid = sess_json["session_id"].as_str().unwrap();
    let token = sess_json["session_token"].as_str().unwrap();

    let pick_resp = app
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
    assert_eq!(pick_resp.status(), StatusCode::OK);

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
    assert_eq!(fin_resp.status(), StatusCode::OK);
    let fin_bytes = axum::body::to_bytes(fin_resp.into_body(), 65536)
        .await
        .unwrap();
    let fin_env: DerivedKeyEnvelope = serde_json::from_slice(&fin_bytes).unwrap();
    assert_eq!(fin_env.security_tier, SecurityTier::T4FaceToFace);
    assert!(!fin_env.secret_material.is_empty());
    emitted_secrets.push(fin_env.secret_material);

    // Ensure finalized forge session was evicted from memory
    assert!(state.forge_sessions.lock().await.is_empty());

    // Issue a commercial Data API Key and verify only its SHA-256 hash is persisted
    let key_resp = app
        .clone()
        .oneshot(
            Request::post("/v1/data/api-keys")
                .header("content-type", "application/json")
                .header("x-api-key", "test-api-key")
                .body(Body::from(
                    r#"{"client_name":"ZeroRetentionAuditClient","scopes":["heatmap_insights"]}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(key_resp.status(), StatusCode::CREATED);
    let key_bytes = axum::body::to_bytes(key_resp.into_body(), 65536)
        .await
        .unwrap();
    let issued: IssuedApiKeyResponse = serde_json::from_slice(&key_bytes).unwrap();
    assert!(issued.api_key_once.starts_with("dtk_live_"));

    // Dump all 14 SQLite tables and assert non-empty dump + ZERO occurrences of any secret, raw API key, commitment, or coordinate
    let db_dump = state
        .store
        .lock()
        .await
        .dump_all_table_text_for_audit()
        .unwrap();
    assert!(
        !db_dump.trim().is_empty(),
        "SQLite audit dump must be non-empty"
    );
    assert!(
        db_dump.contains("ARCHITECT:v1.0.0"),
        "SQLite audit dump must contain seeded public metadata"
    );
    assert!(
        db_dump.contains(&sha256_hex(&issued.api_key_once)),
        "SQLite must store SHA-256 hash of issued API key"
    );
    assert!(
        !db_dump.contains(&issued.api_key_once),
        "raw api_key_once leaked into SQLite"
    );
    assert!(
        !db_dump.contains(sentinel_commitment),
        "client commitment leaked into SQLite"
    );
    assert!(
        !db_dump.contains("17.1234567"),
        "private lat leaked into SQLite"
    );
    assert!(
        !db_dump.contains("-96.7654321"),
        "private lon leaked into SQLite"
    );
    for secret in &emitted_secrets {
        assert!(
            !db_dump.contains(secret),
            "private secret material leaked into SQLite"
        );
    }
}

struct TempFileCleanupGuard(Vec<std::path::PathBuf>);

impl Drop for TempFileCleanupGuard {
    fn drop(&mut self) {
        for path in &self.0 {
            let _ = std::fs::remove_file(path);
            let _ = std::fs::remove_file(format!("{}-wal", path.display()));
            let _ = std::fs::remove_file(format!("{}-shm", path.display()));
        }
    }
}

fn dump_all_sqlite_tables(path: &std::path::Path) -> String {
    let conn = rusqlite::Connection::open(path).unwrap();
    let mut tbl_stmt = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
        .unwrap();
    let table_names: Vec<String> = tbl_stmt
        .query_map([], |r| r.get::<_, String>(0))
        .unwrap()
        .map(|r| r.unwrap())
        .collect();

    let mut out = String::new();
    for table in table_names {
        let sql = format!("SELECT * FROM \"{table}\"");
        let mut stmt = conn.prepare(&sql).unwrap();
        let cols = stmt.column_count();
        let mut rows = stmt.query([]).unwrap();
        while let Some(row) = rows.next().unwrap() {
            out.push_str(&format!("[table:{table}] "));
            for i in 0..cols {
                if let Ok(val) = row.get_ref(i) {
                    match val {
                        rusqlite::types::ValueRef::Null => out.push_str("NULL "),
                        rusqlite::types::ValueRef::Integer(v) => {
                            out.push_str(&v.to_string());
                            out.push(' ');
                        }
                        rusqlite::types::ValueRef::Real(v) => {
                            out.push_str(&v.to_string());
                            out.push(' ');
                        }
                        rusqlite::types::ValueRef::Text(b) => {
                            out.push_str(&String::from_utf8_lossy(b));
                            out.push(' ');
                        }
                        rusqlite::types::ValueRef::Blob(b) => {
                            out.push_str(&hex::encode(b));
                            out.push(' ');
                        }
                    }
                }
            }
            out.push('\n');
        }
    }
    out
}

fn collect_sqlite_disk_bytes(path: &std::path::Path) -> Vec<u8> {
    let mut combined = Vec::new();
    for candidate in [
        path.to_path_buf(),
        std::path::PathBuf::from(format!("{}-wal", path.display())),
        std::path::PathBuf::from(format!("{}-shm", path.display())),
    ] {
        if let Ok(bytes) = std::fs::read(&candidate) {
            combined.extend_from_slice(&bytes);
        }
    }
    combined
}

fn sign_facecheck_hmac(secret: &str, ts_sec: i64, body: &str) -> String {
    use hmac::{Hmac, Mac};
    use sha2::Sha256;

    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(ts_sec.to_string().as_bytes());
    mac.update(b".");
    mac.update(body.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

#[tokio::test]
async fn streaming_mode_tcp_mcp_mmdb_audit_never_persists_ip_raw_payload_or_exact_coords() {
    use digitalterrakey_domain::{FishPulseState, StreamDeltaEnvelope};
    use digitalterrakey_server::mmdb::{build_test_city_mmdb, OfflineMmdbLocator};
    use digitalterrakey_server::ticker::process_priority_item;
    use std::net::SocketAddr;
    use std::sync::Arc;
    use std::time::{SystemTime, UNIX_EPOCH};

    let now_sec = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let uid = uuid::Uuid::new_v4();
    let db_path = std::env::temp_dir().join(format!("dtk-audit-public-{uid}.db"));
    let catalog_path = std::env::temp_dir().join(format!("dtk-audit-catalog-{uid}.db"));
    let _cleanup = TempFileCleanupGuard(vec![db_path.clone(), catalog_path.clone()]);

    let cfg = AppConfig::from_lookup(|k| match k {
        "DIGITALTERRAKEY_WORLD_ID" => Some("DTK-W01".into()),
        "DIGITALTERRAKEY_GENESIS_UNIX_SEC" => Some((now_sec - 10).to_string()),
        "DIGITALTERRAKEY_BEACON_SEED_HEX" => Some("5a".repeat(32)),
        "DIGITALTERRAKEY_DB_PATH" => Some(db_path.to_string_lossy().into_owned()),
        "DIGITALTERRAKEY_CATALOG_PATH" => Some(catalog_path.to_string_lossy().into_owned()),
        "DIGITALTERRAKEY_ARCHIVE_SQLITE" => Some("false".into()),
        "DIGITALTERRAKEY_ENABLE_LIVE_INGESTORS" => Some("false".into()),
        "DIGITALTERRAKEY_FACECHECK_SECRETS" => Some("fc-test:test-fc-secret".into()),
        _ => None,
    })
    .unwrap();
    assert!(!cfg.archive_pulses_to_sqlite);

    let mut state = AppState::new(cfg).unwrap();
    let mmdb_bytes = build_test_city_mmdb(&[(
        "198.51.100.77/32",
        "Mexico City",
        "MX",
        19.4326,
        -99.1332,
    )]);
    let mmdb_locator = OfflineMmdbLocator::from_bytes(
        mmdb_bytes,
        vec!["127.0.0.1".parse().unwrap()],
    )
    .unwrap();
    let mmdb_debug = format!("{mmdb_locator:?}");
    assert!(!mmdb_debug.contains("198.51.100.77"));
    assert!(!mmdb_debug.contains("19.4326"));
    assert!(!mmdb_debug.contains("-99.1332"));
    Arc::get_mut(&mut state).unwrap().mmdb = Arc::new(mmdb_locator);

    // Baseline check: only the pre-seeded USGS-RING-FIRE buoy row carries 19.4326 / -99.1332
    // (once in `lat`/`lon` columns and once inside `last_telemetry_json` in `PublicStore`).
    let baseline_store_dump = state
        .store
        .lock()
        .await
        .dump_all_table_text_for_audit()
        .unwrap();
    let baseline_store_lat_hits = baseline_store_dump.matches("19.4326").count();
    let baseline_store_lon_hits = baseline_store_dump.matches("-99.1332").count();
    assert_eq!(baseline_store_lat_hits, 2);
    assert_eq!(baseline_store_lon_hits, 2);

    let baseline_public_tables_dump = dump_all_sqlite_tables(&db_path);
    let baseline_catalog_tables_dump = dump_all_sqlite_tables(&catalog_path);
    let baseline_public_lat_hits = baseline_public_tables_dump.matches("19.4326").count();
    let baseline_public_lon_hits = baseline_public_tables_dump.matches("-99.1332").count();
    let baseline_catalog_lat_hits = baseline_catalog_tables_dump.matches("19.4326").count();
    let baseline_catalog_lon_hits = baseline_catalog_tables_dump.matches("-99.1332").count();
    assert_eq!(baseline_catalog_lat_hits, 1);
    assert_eq!(baseline_catalog_lon_hits, 1);

    let baseline_public_disk_bytes = collect_sqlite_disk_bytes(&db_path);
    let baseline_catalog_disk_bytes = collect_sqlite_disk_bytes(&catalog_path);
    let baseline_public_disk_lat_hits = baseline_public_disk_bytes
        .windows(b"19.4326".len())
        .filter(|w| *w == b"19.4326")
        .count();
    let baseline_public_disk_lon_hits = baseline_public_disk_bytes
        .windows(b"-99.1332".len())
        .filter(|w| *w == b"-99.1332")
        .count();
    let baseline_catalog_disk_lat_hits = baseline_catalog_disk_bytes
        .windows(b"19.4326".len())
        .filter(|w| *w == b"19.4326")
        .count();
    let baseline_catalog_disk_lon_hits = baseline_catalog_disk_bytes
        .windows(b"-99.1332".len())
        .filter(|w| *w == b"-99.1332")
        .count();
    assert_eq!(baseline_catalog_disk_lat_hits, 0);
    assert_eq!(baseline_catalog_disk_lon_hits, 0);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let base_url = format!("http://{addr}");
    let srv_handle = tokio::spawn({
        let srv_state = state.clone();
        async move {
            let _ = axum::serve(
                listener,
                build_router(srv_state).into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await;
        }
    });

    let client = reqwest::Client::new();
    let sentinel_ip = "198.51.100.77";
    let sentinel_payload = "SECRET_RAW_PROMPT_TOKEN";

    // 1. Live TCP POST /mcp dtk_push_pulse with trusted X-Forwarded-For sentinel IP & secret payload
    let push_resp: Value = client
        .post(format!("{base_url}/mcp"))
        .header("x-forwarded-for", sentinel_ip)
        .json(&serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": {
                "name": "dtk_push_pulse",
                "arguments": {
                    "basin_id": "river:public-global",
                    "payload": sentinel_payload,
                    "occurred_at_ms": now_sec * 1000
                }
            }
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let push_sc = &push_resp["result"]["structuredContent"];
    assert_eq!(push_sc["accepted"], true);
    assert_eq!(push_sc["coarse_geo"]["approx_city"], "Mexico City");
    assert_eq!(push_sc["coarse_geo"]["approx_country"], "MX");
    assert!((push_sc["coarse_geo"]["approx_lat"].as_f64().unwrap() - 19.4).abs() < 1e-6);
    assert!((push_sc["coarse_geo"]["approx_lon"].as_f64().unwrap() - (-99.1)).abs() < 1e-6);

    // 2. Live TCP POST /mcp dtk_push_facecheck_pulse birth + drain + tick 1
    let fish_id = "c".repeat(64);
    let birth_args = serde_json::json!({
        "fish_id": fish_id,
        "event_kind": "birth",
        "identity_tier": "kyc_id_verified",
        "is_master": true,
        "event_hash": "audit-fc-birth-1",
        "coarse_region": { "lat": 19.4, "lon": -99.1, "precision_km": 11.1 },
        "occurred_at_ms": now_sec * 1000
    });
    let birth_sig = sign_facecheck_hmac(
        "test-fc-secret",
        now_sec,
        &serde_json::to_string(&birth_args).unwrap(),
    );
    let birth_resp: Value = client
        .post(format!("{base_url}/mcp"))
        .header("x-forwarded-for", sentinel_ip)
        .header("x-facecheck-key-id", "fc-test")
        .header("x-facecheck-timestamp", now_sec.to_string())
        .header("x-facecheck-signature", birth_sig)
        .json(&serde_json::json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": { "name": "dtk_push_facecheck_pulse", "arguments": birth_args }
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(
        birth_resp["result"]["structuredContent"]["receipt"]["event_kind"],
        "birth"
    );

    let mut verified_rx = state.verified_rx.lock().await.take().unwrap();
    let mut public_mcp_rx = state.public_mcp_rx.lock().await.take().unwrap();
    while let Ok(item) = verified_rx.try_recv() {
        process_priority_item(&state, item).await;
    }
    while let Ok(item) = public_mcp_rx.try_recv() {
        process_priority_item(&state, item).await;
    }
    let _ = run_single_tick(&state, now_sec + 1).await;

    // 3. Live TCP POST /mcp dtk_push_facecheck_pulse pulse_end + drain + tick 2
    let end_args = serde_json::json!({
        "fish_id": fish_id,
        "event_kind": "pulse_end",
        "identity_tier": "kyc_id_verified",
        "event_hash": "audit-fc-end-1",
        "occurred_at_ms": (now_sec + 1) * 1000
    });
    let end_sig = sign_facecheck_hmac(
        "test-fc-secret",
        now_sec,
        &serde_json::to_string(&end_args).unwrap(),
    );
    let end_resp: Value = client
        .post(format!("{base_url}/mcp"))
        .header("x-forwarded-for", sentinel_ip)
        .header("x-facecheck-key-id", "fc-test")
        .header("x-facecheck-timestamp", now_sec.to_string())
        .header("x-facecheck-signature", end_sig)
        .json(&serde_json::json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": { "name": "dtk_push_facecheck_pulse", "arguments": end_args }
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(
        end_resp["result"]["structuredContent"]["receipt"]["event_kind"],
        "pulse_end"
    );

    while let Ok(item) = verified_rx.try_recv() {
        process_priority_item(&state, item).await;
    }
    while let Ok(item) = public_mcp_rx.try_recv() {
        process_priority_item(&state, item).await;
    }
    let _ = run_single_tick(&state, now_sec + 2).await;

    // 4. Verify live RAM /v1/stream/snapshot serves quantized 19.4 / -99.1 and Flatline fish
    let snap: StreamDeltaEnvelope = client
        .get(format!("{base_url}/v1/stream/snapshot"))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(snap.delta.active_basins.len(), 1);
    let basin = &snap.delta.active_basins[0];
    assert_eq!(basin.basin_id, "river:public-global");
    assert_eq!(basin.approx_country.as_deref(), Some("MX"));
    assert!((basin.approx_lat.unwrap() - 19.4).abs() < 1e-6);
    assert!((basin.approx_lon.unwrap() - (-99.1)).abs() < 1e-6);
    assert_eq!(snap.delta.active_school_delta.len(), 1);
    assert_eq!(
        snap.delta.active_school_delta[0].pulse_state,
        FishPulseState::Flatline
    );
    assert_eq!(snap.delta.active_school_delta[0].ecg_amplitude, 0.0);

    // 5. Stop TCP server, capture PublicStore dump, drop AppState to flush SQLite, and audit ALL tables + raw bytes
    srv_handle.abort();
    let _ = srv_handle.await;

    let store_dump = state
        .store
        .lock()
        .await
        .dump_all_table_text_for_audit()
        .unwrap();
    assert!(store_dump.contains("ARCHITECT:v1.0.0"));
    drop(state);

    let public_tables_dump = dump_all_sqlite_tables(&db_path);
    let catalog_tables_dump = dump_all_sqlite_tables(&catalog_path);
    assert!(!public_tables_dump.trim().is_empty());
    assert!(catalog_tables_dump.contains("DTK-W01"));

    let public_conn = rusqlite::Connection::open(&db_path).unwrap();
    let public_pulses_count: i64 = public_conn
        .query_row("SELECT COUNT(*) FROM public_pulses", [], |r| r.get(0))
        .unwrap();
    assert_eq!(
        public_pulses_count, 0,
        "archive_pulses_to_sqlite=false must persist 0 rows in public_pulses"
    );
    drop(public_conn);

    let public_disk_bytes = collect_sqlite_disk_bytes(&db_path);
    let catalog_disk_bytes = collect_sqlite_disk_bytes(&catalog_path);
    let public_disk_text = String::from_utf8_lossy(&public_disk_bytes);
    let catalog_disk_text = String::from_utf8_lossy(&catalog_disk_bytes);

    for forbidden in [sentinel_ip, sentinel_payload, "Mexico City"] {
        assert!(
            !store_dump.contains(forbidden),
            "forbidden value '{forbidden}' leaked into PublicStore audit dump"
        );
        assert!(
            !public_tables_dump.contains(forbidden),
            "forbidden value '{forbidden}' leaked into public SQLite tables"
        );
        assert!(
            !catalog_tables_dump.contains(forbidden),
            "forbidden value '{forbidden}' leaked into catalog SQLite tables"
        );
        assert!(
            !public_disk_text.contains(forbidden)
                && !public_disk_bytes
                    .windows(forbidden.len())
                    .any(|w| w == forbidden.as_bytes()),
            "forbidden value '{forbidden}' leaked into raw public SQLite bytes on disk"
        );
        assert!(
            !catalog_disk_text.contains(forbidden)
                && !catalog_disk_bytes
                    .windows(forbidden.len())
                    .any(|w| w == forbidden.as_bytes()),
            "forbidden value '{forbidden}' leaked into raw catalog SQLite bytes on disk"
        );
    }

    // Verify exact MMDB coordinates (19.4326, -99.1332) never increased beyond the pre-seeded
    // USGS-RING-FIRE buoy baseline and never leaked into any non-buoy table or raw disk bytes.
    assert_eq!(store_dump.matches("19.4326").count(), baseline_store_lat_hits);
    assert_eq!(store_dump.matches("-99.1332").count(), baseline_store_lon_hits);
    assert_eq!(
        public_tables_dump.matches("19.4326").count(),
        baseline_public_lat_hits
    );
    assert_eq!(
        public_tables_dump.matches("-99.1332").count(),
        baseline_public_lon_hits
    );
    assert_eq!(
        catalog_tables_dump.matches("19.4326").count(),
        baseline_catalog_lat_hits
    );
    assert_eq!(
        catalog_tables_dump.matches("-99.1332").count(),
        baseline_catalog_lon_hits
    );
    assert_eq!(
        public_disk_bytes
            .windows(b"19.4326".len())
            .filter(|w| *w == b"19.4326")
            .count(),
        baseline_public_disk_lat_hits
    );
    assert_eq!(
        public_disk_bytes
            .windows(b"-99.1332".len())
            .filter(|w| *w == b"-99.1332")
            .count(),
        baseline_public_disk_lon_hits
    );
    assert_eq!(
        catalog_disk_bytes
            .windows(b"19.4326".len())
            .filter(|w| *w == b"19.4326")
            .count(),
        baseline_catalog_disk_lat_hits
    );
    assert_eq!(
        catalog_disk_bytes
            .windows(b"-99.1332".len())
            .filter(|w| *w == b"-99.1332")
            .count(),
        baseline_catalog_disk_lon_hits
    );

    let strip_buoy_tables = |dump: &str| -> String {
        dump.lines()
            .filter(|line| {
                !line.starts_with("[table:buoys]") && !line.starts_with("[table:catalog_buoys]")
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    let non_buoy_public = strip_buoy_tables(&public_tables_dump);
    let non_buoy_catalog = strip_buoy_tables(&catalog_tables_dump);
    for exact_coord in ["19.4326", "-99.1332"] {
        assert!(
            !non_buoy_public.contains(exact_coord),
            "unquantized MMDB coordinate '{exact_coord}' leaked into non-buoy public SQLite table"
        );
        assert!(
            !non_buoy_catalog.contains(exact_coord),
            "unquantized MMDB coordinate '{exact_coord}' leaked into non-buoy catalog SQLite table"
        );
    }
}
