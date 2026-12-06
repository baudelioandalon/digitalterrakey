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
