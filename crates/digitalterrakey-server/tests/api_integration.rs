use axum::body::Body;
use axum::http::{Request, StatusCode};
use digitalterrakey_crypto::{verify_merkle_proof, verify_public_pulse};
use digitalterrakey_domain::*;
use digitalterrakey_server::build_router;
use digitalterrakey_server::state::{sha256_hex, AppConfig, AppState};
use digitalterrakey_server::ticker::run_single_tick;
use hmac::{Hmac, Mac};
use serde_json::Value;
use sha2::Sha256;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tower::ServiceExt;

async fn body_json(resp: axum::response::Response) -> Value {
    let bytes = axum::body::to_bytes(resp.into_body(), 1024 * 1024)
        .await
        .unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

fn sign_facecheck(secret: &str, ts_sec: i64, body: &str) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(ts_sec.to_string().as_bytes());
    mac.update(b".");
    mac.update(body.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

#[tokio::test]
async fn end_to_end_beacon_proof_forge_derive_facecheck_and_fail_closed() {
    let state = AppState::new(AppConfig::in_memory_for_test()).unwrap();
    let tick_msg = run_single_tick(&state, 1_700_000_010).await;
    let app = build_router(state.clone());

    // 1. Discovery & OpenAPI 3.1
    let well_known = app
        .clone()
        .oneshot(
            Request::get("/.well-known/digitalterrakey.json")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(well_known.status(), StatusCode::OK);
    let wk_json = body_json(well_known).await;
    assert_eq!(wk_json["architect_version"], ARCHITECT_VERSION);
    let pub_key_hex = wk_json["beacon_public_key_hex"]
        .as_str()
        .unwrap()
        .to_string();

    let openapi = app
        .clone()
        .oneshot(
            Request::get("/v1/openapi.json")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(openapi.status(), StatusCode::OK);

    // 2. Latest beacon + Ed25519 signature + Merkle inclusion proof
    let latest = app
        .clone()
        .oneshot(
            Request::get("/v1/beacon/latest")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(latest.status(), StatusCode::OK);
    let pulse: PublicPulse = serde_json::from_value(body_json(latest).await).unwrap();
    verify_public_pulse(&pulse, &pub_key_hex).unwrap();

    let buoy_id = &tick_msg.buoys[0].buoy_id;
    let proof_resp = app
        .clone()
        .oneshot(
            Request::get(format!(
                "/v1/beacon/{}/proof/{}",
                pulse.tick_unix_sec, buoy_id
            ))
            .body(Body::empty())
            .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(proof_resp.status(), StatusCode::OK);
    let proof: MerkleInclusionProof = serde_json::from_value(body_json(proof_resp).await).unwrap();
    assert!(verify_merkle_proof(&proof));

    // 3. Programmatic key derivation (T4 face-to-face 512-bit + auth enforcement)
    let unauth = app
        .clone()
        .oneshot(
            Request::post("/v1/keys/derive")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"lat":20.65,"lon":-103.35,"zoom":26.0,"format":"raw_seed"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(unauth.status(), StatusCode::UNAUTHORIZED);

    let derived = app
        .clone()
        .oneshot(
            Request::post("/v1/keys/derive")
                .header("content-type", "application/json")
                .header("x-api-key", "test-api-key")
                .body(Body::from(
                    r#"{"lat":20.6597,"lon":-103.3496,"zoom":26.0,"format":"raw_seed"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(derived.status(), StatusCode::OK);
    let env: DerivedKeyEnvelope = serde_json::from_value(body_json(derived).await).unwrap();
    assert_eq!(env.security_tier, SecurityTier::T4FaceToFace);
    assert_eq!(env.output_bits, 512);

    // 4. Interactive second-by-second forge flow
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
    let sess_json = body_json(sess_resp).await;
    let sid = sess_json["session_id"].as_str().unwrap();
    let token = sess_json["session_token"].as_str().unwrap();

    let pick_resp = app
        .clone()
        .oneshot(
            Request::post(format!("/v1/forge/{sid}/pick"))
                .header("content-type", "application/json")
                .header("x-forge-token", token)
                .body(Body::from(r#"{"lat":20.6597,"lon":-103.3496,"zoom":15.5}"#))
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
                .body(Body::from(r#"{"format":"bip39"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(fin_resp.status(), StatusCode::OK);
    let forged: DerivedKeyEnvelope = serde_json::from_value(body_json(fin_resp).await).unwrap();
    assert_eq!(forged.security_tier, SecurityTier::T3Reef);
    assert_eq!(forged.secret_material.split_whitespace().count(), 24);

    // 5. FaceCheck HMAC webhook + snapshot receipt lookup by fish_id, date range, and kyc_id_verified tier
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let fish_id = "a".repeat(64);
    let fc_body = format!(
        r#"{{"fish_id":"{}","event_kind":"birth","identity_tier":"kyc_id_verified","event_hash":"fc-e2e-1","occurred_at_ms":{}}}"#,
        fish_id,
        now * 1000
    );
    let sig = sign_facecheck("test-fc-secret", now, &fc_body);

    let fc_resp = app
        .clone()
        .oneshot(
            Request::post("/v1/ingest/facecheck/pulse")
                .header("content-type", "application/json")
                .header("x-facecheck-key-id", "fc-test")
                .header("x-facecheck-timestamp", now.to_string())
                .header("x-facecheck-signature", sig)
                .body(Body::from(fc_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(fc_resp.status(), StatusCode::ACCEPTED);

    // 5b. Lighthouse maritime/customs docking + arrival history
    let dock_resp = app
        .clone()
        .oneshot(
            Request::post("/v1/lighthouses/LH-MXZLO/dock")
                .header("content-type", "application/json")
                .header("x-api-key", "test-api-key")
                .body(Body::from(
                    r#"{"vessel_ref":"MMSI-345001234","drop_kind":"customs_clearance","customs_ref_hash":"aaaa1111","payload_digest_hex":"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(dock_resp.status(), StatusCode::ACCEPTED);

    // Drain ingest channel into wave engine and advance a tick to persist receipts & arrivals
    if let Some(mut rx) = state.ingest_rx.lock().await.take() {
        while let Ok(msg) = rx.try_recv() {
            let mut w = state.wave.lock().await;
            match msg {
                digitalterrakey_ingestors::IngestMessage::Buoy(t) => w.upsert_buoy_telemetry(t),
                digitalterrakey_ingestors::IngestMessage::BuoyOriginAndTelemetry(o, t) => {
                    w.register_or_update_buoy(o, t);
                }
                digitalterrakey_ingestors::IngestMessage::Tide(e) => w.push_tide_event(e),
                digitalterrakey_ingestors::IngestMessage::Bio(b) => w.push_bio_event(b),
                digitalterrakey_ingestors::IngestMessage::Maritime(m) => w.push_maritime_event(m),
                digitalterrakey_ingestors::IngestMessage::Kraken(k) => w.push_kraken_alert(k),
                digitalterrakey_ingestors::IngestMessage::PingCurrent(_) => {}
            }
        }
    }
    let _ = run_single_tick(&state, now + 1).await;

    let arrivals = app
        .clone()
        .oneshot(
            Request::get("/v1/lighthouses/LH-MXZLO/arrivals")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(arrivals.status(), StatusCode::OK);
    assert_eq!(body_json(arrivals).await.as_array().unwrap().len(), 1);

    let snaps = app
        .clone()
        .oneshot(
            Request::get(format!(
                "/v1/fish/{fish_id}/snapshots?from_ms={}&to_ms={}&identity_tier=kyc_id_verified",
                (now - 10) * 1000,
                (now + 10) * 1000
            ))
            .body(Body::empty())
            .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(snaps.status(), StatusCode::OK);
    assert_eq!(body_json(snaps).await.as_array().unwrap().len(), 1);

    // 5c. Fish consumption ("un pez se come a otro pez": Master younger absorbs older non-master)
    let master_fish = "b".repeat(64);
    let consume_body = format!(
        r#"{{"fish_id":"{}","event_kind":"consume","identity_tier":"kyc_id_verified","is_master":true,"consumed_fish_id":"{}","peer_is_master":false,"peer_born_at_ms":{},"event_hash":"fc-e2e-consume-1","occurred_at_ms":{}}}"#,
        master_fish,
        fish_id,
        (now - 500) * 1000,
        (now + 1) * 1000
    );
    let sig2 = sign_facecheck("test-fc-secret", now, &consume_body);
    let consume_resp = app
        .clone()
        .oneshot(
            Request::post("/v1/ingest/facecheck/pulse")
                .header("content-type", "application/json")
                .header("x-facecheck-key-id", "fc-test")
                .header("x-facecheck-timestamp", now.to_string())
                .header("x-facecheck-signature", sig2)
                .body(Body::from(consume_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(consume_resp.status(), StatusCode::ACCEPTED);
    // Note: in this test ingest_rx was moved earlier, so push directly via wave engine for deterministic tick check
    {
        let mut w = state.wave.lock().await;
        w.push_bio_event(BioPulseTickEvent {
            fish_id: master_fish.clone(),
            event_kind: FaceCheckEventKind::Consume,
            identity_tier: IdentityTier::KycIdVerified,
            is_master: true,
            consumed_fish_id: Some(fish_id.clone()),
            peer_is_master: Some(false),
            peer_born_at_ms: Some((now - 500) * 1000),
            fragment: TwoCharFragment::new('5', 'e').unwrap(),
            coarse_region: None,
            occurred_at_ms: (now + 1) * 1000,
        });
    }
    let _ = run_single_tick(&state, now + 2).await;

    let prof_resp = app
        .clone()
        .oneshot(
            Request::get(format!("/v1/fish/{fish_id}/profile?window=day"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(prof_resp.status(), StatusCode::OK);
    let prof: FishProfile = serde_json::from_value(body_json(prof_resp).await).unwrap();
    assert_eq!(prof.fish_id, master_fish);
    assert_eq!(prof.consumed_fish.len(), 1);
    assert_eq!(prof.consumed_fish[0].win_reason, FishWinReason::MasterPrecedence);
    assert!(prof.diet.total_verifications >= 2);

    // 5d. In-game player probe scanning nearby businesses (both without FaceCheck and logged-in with FaceCheck)
    let probe_anon = app
        .clone()
        .oneshot(
            Request::post("/v1/probe/scan")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"lat":20.6597,"lon":-103.3496,"zoom":22.0,"radius_m":500,"discovered_places":[{"place_id":"poi-cafe-gdl-1","name":"Cafe Sin Web","lat":20.6598,"lon":-103.3495,"has_website":false,"has_app":false}]}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(probe_anon.status(), StatusCode::OK);
    let scan_anon: ProbeScanResponse = serde_json::from_value(body_json(probe_anon).await).unwrap();
    assert_eq!(
        scan_anon.probe_identity_state,
        ProbeIdentityState::AnonymousDigital
    );
    assert_eq!(scan_anon.places.len(), 1);
    assert!(scan_anon.places[0].niche_alert);
    digitalterrakey_crypto::verify_place_signature(
        &scan_anon.places[0].place_hash_hex,
        &scan_anon.places[0].signature_hex,
        &pub_key_hex,
    )
    .unwrap();

    let probe_fc = app
        .clone()
        .oneshot(
            Request::post("/v1/probe/scan")
                .header("content-type", "application/json")
                .body(Body::from(format!(
                    r#"{{"lat":20.6597,"lon":-103.3496,"zoom":22.0,"radius_m":500,"actor_fish_id":"{fish_id}"}}"#
                )))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(probe_fc.status(), StatusCode::OK);
    let scan_fc: ProbeScanResponse = serde_json::from_value(body_json(probe_fc).await).unwrap();
    assert_eq!(
        scan_fc.probe_identity_state,
        ProbeIdentityState::FacecheckKycVerified
    );
    assert_eq!(scan_fc.resolved_fish_id.as_deref(), Some(master_fish.as_str()));

    // 5e. Defensive honeypot event + simulated Kraken outage drill + alerts feed
    let hp_resp = app
        .clone()
        .oneshot(
            Request::post("/v1/threat/honeypot")
                .header("content-type", "application/json")
                .header("x-api-key", "test-api-key")
                .body(Body::from(
                    r#"{"sensor_id":"fc-hp-gdl-01","region_name":"MX-West","lat":20.66,"lon":-103.35,"attack_vector":"credential_stuffing","source_asn":"AS64512","payload_digest_hex":"abcd1234","severity":"high"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(hp_resp.status(), StatusCode::ACCEPTED);

    let sim_resp = app
        .clone()
        .oneshot(
            Request::post("/v1/threat/kraken/simulate")
                .header("content-type", "application/json")
                .header("x-api-key", "test-api-key")
                .body(Body::from(
                    r#"{"region_name":"North-Atlantic-Cable","lat":45.0,"lon":-30.0,"radius_km":1200,"severity":"critical","summary":"Simulated BGP outage drill"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(sim_resp.status(), StatusCode::ACCEPTED);

    let alerts_real_only = app
        .clone()
        .oneshot(
            Request::get("/v1/threat/alerts?include_simulations=false")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(alerts_real_only.status(), StatusCode::OK);
    assert_eq!(body_json(alerts_real_only).await.as_array().unwrap().len(), 1);

    // 5f. Scoped commercial Data API Key + Heatmap & Top-5 Places Insights
    let key_resp = app
        .clone()
        .oneshot(
            Request::post("/v1/data/api-keys")
                .header("content-type", "application/json")
                .header("x-api-key", "test-api-key")
                .body(Body::from(
                    r#"{"client_name":"VallartaAnalytics","scopes":["heatmap_insights"]}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(key_resp.status(), StatusCode::CREATED);
    let issued: IssuedApiKeyResponse = serde_json::from_value(body_json(key_resp).await).unwrap();

    let top_resp = app
        .clone()
        .oneshot(
            Request::get("/v1/insights/top-places?lat=20.6597&lon=-103.3496&radius_km=10&limit=5")
                .header("x-api-key", &issued.api_key_once)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(top_resp.status(), StatusCode::OK);
    assert_eq!(body_json(top_resp).await.as_array().unwrap().len(), 1);

    let hm_resp = app
        .clone()
        .oneshot(
            Request::get("/v1/insights/heatmap?zoom=14")
                .header("x-api-key", &issued.api_key_once)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(hm_resp.status(), StatusCode::OK);
    assert!(!body_json(hm_resp).await.as_array().unwrap().is_empty());

    // 6. Fail-closed 503 when EntropyHealth is Halted
    state.wave.lock().await.set_os_rng_ok(false);
    let _ = run_single_tick(&state, now + 3).await;
    let halted = app
        .oneshot(
            Request::post("/v1/keys/derive")
                .header("content-type", "application/json")
                .header("x-api-key", "test-api-key")
                .body(Body::from(
                    r#"{"lat":20.65,"lon":-103.35,"zoom":10.0,"format":"raw_seed"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(halted.status(), StatusCode::SERVICE_UNAVAILABLE);
    let err = body_json(halted).await;
    assert_eq!(err["error_code"], "ENTROPY_HALTED");
}

#[tokio::test]
async fn openapi_spec_exposes_all_documented_paths() {
    let state = AppState::new(AppConfig::in_memory_for_test()).unwrap();
    let app = build_router(state);

    let resp = app
        .oneshot(
            Request::get("/v1/openapi.json")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let doc = body_json(resp).await;
    assert!(doc["openapi"].as_str().unwrap().starts_with("3.1."));
    assert_eq!(doc["info"]["title"], "DigitalTerraKey Core API");
    assert_eq!(doc["info"]["version"], "1.0.0");

    let expected_paths = [
        ("/.well-known/digitalterrakey.json", "get"),
        ("/v1/architect/versions", "get"),
        ("/v1/openapi.json", "get"),
        ("/v1/health", "get"),
        ("/v1/health/metrics", "get"),
        ("/v1/buoys", "get"),
        ("/v1/genesis", "get"),
        ("/v1/catalog/v1", "get"),
        ("/v1/stream/snapshot", "get"),
        ("/v1/beacon/latest", "get"),
        ("/v1/beacon/{tick}", "get"),
        ("/v1/beacon/{tick}/proof/{buoy_id}", "get"),
        ("/v1/reefs", "get"),
        ("/v1/probe/scan", "post"),
        ("/v1/stream", "get"),
        ("/v1/fish/{fish_id}/snapshots", "get"),
        ("/v1/fish/{fish_id}/profile", "get"),
        ("/v1/lighthouses", "get"),
        ("/v1/lighthouses/{lighthouse_id}/dock", "post"),
        ("/v1/lighthouses/{lighthouse_id}/arrivals", "get"),
        ("/v1/threat/honeypot", "post"),
        ("/v1/threat/kraken/simulate", "post"),
        ("/v1/threat/alerts", "get"),
        ("/v1/ping/currents", "get"),
        ("/v1/insights/heatmap", "get"),
        ("/v1/insights/top-places", "get"),
        ("/v1/data/api-keys", "post"),
        ("/v1/keys/derive", "post"),
        ("/v1/forge/session", "post"),
        ("/v1/forge/{id}/pick", "post"),
        ("/v1/forge/{id}/finalize", "post"),
        ("/v1/accounts/events", "post"),
        ("/v1/ingest/facecheck/pulse", "post"),
    ];
    for (path, method) in expected_paths {
        assert!(
            doc["paths"][path][method].is_object(),
            "missing OpenAPI operation {method} {path}"
        );
    }

    type ExpectedParam = (&'static str, &'static str);
    type ParamCheck = (&'static str, &'static str, &'static [ExpectedParam]);
    let param_checks: &[ParamCheck] = &[
        ("/v1/beacon/{tick}", "get", &[("tick", "path")]),
        (
            "/v1/beacon/{tick}/proof/{buoy_id}",
            "get",
            &[("tick", "path"), ("buoy_id", "path")],
        ),
        (
            "/v1/lighthouses/{lighthouse_id}/dock",
            "post",
            &[("lighthouse_id", "path")],
        ),
        (
            "/v1/lighthouses/{lighthouse_id}/arrivals",
            "get",
            &[("lighthouse_id", "path")],
        ),
        ("/v1/forge/{id}/pick", "post", &[("id", "path")]),
        ("/v1/forge/{id}/finalize", "post", &[("id", "path")]),
        (
            "/v1/reefs",
            "get",
            &[
                ("water_type", "query"),
                ("ecosystem_kind", "query"),
                ("presence_state", "query"),
            ],
        ),
        (
            "/v1/fish/{fish_id}/snapshots",
            "get",
            &[
                ("fish_id", "path"),
                ("from_ms", "query"),
                ("to_ms", "query"),
                ("identity_tier", "query"),
            ],
        ),
        (
            "/v1/fish/{fish_id}/profile",
            "get",
            &[
                ("fish_id", "path"),
                ("window", "query"),
                ("from_ms", "query"),
                ("to_ms", "query"),
            ],
        ),
        (
            "/v1/threat/alerts",
            "get",
            &[("severity", "query"), ("include_simulations", "query")],
        ),
        ("/v1/insights/heatmap", "get", &[("zoom", "query")]),
        (
            "/v1/insights/top-places",
            "get",
            &[
                ("lat", "query"),
                ("lon", "query"),
                ("radius_km", "query"),
                ("limit", "query"),
            ],
        ),
    ];
    for (path, method, expected_params) in param_checks {
        let params = doc["paths"][*path][*method]["parameters"]
            .as_array()
            .unwrap_or_else(|| panic!("missing parameters on {method} {path}"));
        for (name, location) in *expected_params {
            assert!(
                params.iter().any(|p| {
                    p["name"] == *name && p["in"] == *location && p["schema"].is_object()
                }),
                "missing OpenAPI parameter {name} ({location}) on {method} {path}"
            );
        }
    }

    assert!(!doc["components"]["schemas"]
        .as_object()
        .unwrap()
        .is_empty());
}

#[tokio::test]
async fn ws_stream_upgrades_and_delivers_live_tick_messages() {
    let state = AppState::new(AppConfig::in_memory_for_test()).unwrap();
    let app = build_router(state.clone());

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server_handle = tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
    let req = format!(
        "GET /v1/stream HTTP/1.1\r\nHost: {addr}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n"
    );
    stream.write_all(req.as_bytes()).await.unwrap();

    let mut buf = Vec::new();
    let mut tmp = [0u8; 1024];
    let header_end = tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            let n = stream.read(&mut tmp).await.unwrap();
            assert!(n > 0, "EOF before WebSocket upgrade headers");
            buf.extend_from_slice(&tmp[..n]);
            if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                return pos + 4;
            }
        }
    })
    .await
    .expect("timeout waiting for WebSocket handshake");

    let headers_str = String::from_utf8_lossy(&buf[..header_end]);
    assert!(headers_str.starts_with("HTTP/1.1 101 "));
    assert!(headers_str
        .to_ascii_lowercase()
        .contains("sec-websocket-accept: s3pplmbitxaq9kygzzhzrbk+xoo="));

    let mut leftover = buf.split_off(header_end);

    tokio::time::timeout(Duration::from_secs(2), async {
        while state.stream_tx.receiver_count() == 0 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("WebSocket handler subscribed to stream_tx");

    let expected_tick = 1_700_000_055;
    let _ = run_single_tick(&state, expected_tick).await;

    let frame_payload = tokio::time::timeout(Duration::from_secs(2), async {
        while leftover.len() < 2 {
            let n = stream.read(&mut tmp).await.unwrap();
            assert!(n > 0, "EOF waiting for WS frame header");
            leftover.extend_from_slice(&tmp[..n]);
        }
        let b0 = leftover[0];
        let b1 = leftover[1];
        assert_eq!(b0 & 0x80, 0x80, "expected FIN frame");
        assert_eq!(b0 & 0x0f, 0x01, "expected text opcode");
        assert_eq!(b1 & 0x80, 0x00, "server frames must be unmasked");

        let mut offset = 2usize;
        let len_code = (b1 & 0x7f) as usize;
        let payload_len = match len_code {
            126 => {
                while leftover.len() < offset + 2 {
                    let n = stream.read(&mut tmp).await.unwrap();
                    leftover.extend_from_slice(&tmp[..n]);
                }
                let len = u16::from_be_bytes([leftover[offset], leftover[offset + 1]]) as usize;
                offset += 2;
                len
            }
            127 => {
                while leftover.len() < offset + 8 {
                    let n = stream.read(&mut tmp).await.unwrap();
                    leftover.extend_from_slice(&tmp[..n]);
                }
                let mut arr = [0u8; 8];
                arr.copy_from_slice(&leftover[offset..offset + 8]);
                offset += 8;
                u64::from_be_bytes(arr) as usize
            }
            n => n,
        };

        while leftover.len() < offset + payload_len {
            let n = stream.read(&mut tmp).await.unwrap();
            assert!(n > 0, "EOF waiting for WS frame payload");
            leftover.extend_from_slice(&tmp[..n]);
        }
        leftover[offset..offset + payload_len].to_vec()
    })
    .await
    .expect("timeout reading WS tick frame");

    let tick_msg: StreamTickMessage = serde_json::from_slice(&frame_payload).unwrap();
    assert_eq!(tick_msg.pulse.tick_unix_sec, expected_tick);
    verify_public_pulse(&tick_msg.pulse, &state.signer.public_key_hex()).unwrap();

    server_handle.abort();
}

#[tokio::test]
async fn secondary_endpoints_and_error_handling_paths() {
    let state = AppState::new(AppConfig::in_memory_for_test()).unwrap();
    {
        let store = state.store.lock().await;
        store
            .upsert_geographic_account(
                "acct-gdl-1",
                "Guadalajara Plaza",
                20.6597,
                -103.3496,
                &sha256_hex("acct-secret-1"),
            )
            .unwrap();
        store
            .upsert_ping_current(&PingCurrent {
                target_id: "PING-GDL".into(),
                org_group: "CoreMesh".into(),
                url: "https://1.1.1.1".into(),
                lat: 20.6597,
                lon: -103.3496,
                is_up: true,
                rtt_ms: 14.2,
                tide_height_index: 0.142,
                current_knots: 0.568,
                fragment: TwoCharFragment::new('3', 'c').unwrap(),
                probed_at_ms: 1_700_000_000_000,
            })
            .unwrap();
    }
    let _ = run_single_tick(&state, 1_700_000_020).await;
    let app = build_router(state);

    // Architect versions, health, buoys, beacon by tick, missing tick & missing buoy
    let vers = app
        .clone()
        .oneshot(
            Request::get("/v1/architect/versions")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(vers.status(), StatusCode::OK);
    assert_eq!(body_json(vers).await[0]["version"], ARCHITECT_VERSION);

    let health = app
        .clone()
        .oneshot(Request::get("/v1/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(health.status(), StatusCode::OK);
    let h_json = body_json(health).await;
    assert_eq!(h_json["last_tick_unix_sec"], 1_700_000_020);
    assert!(h_json["active_buoys"].as_u64().unwrap() >= 8);

    let buoys = app
        .clone()
        .oneshot(Request::get("/v1/buoys").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(buoys.status(), StatusCode::OK);
    assert!(body_json(buoys).await.as_array().unwrap().len() >= 8);

    let by_tick = app
        .clone()
        .oneshot(
            Request::get("/v1/beacon/1700000020")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(by_tick.status(), StatusCode::OK);

    let missing_tick = app
        .clone()
        .oneshot(
            Request::get("/v1/beacon/9999999999")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(missing_tick.status(), StatusCode::NOT_FOUND);

    let missing_buoy = app
        .clone()
        .oneshot(
            Request::get("/v1/beacon/1700000020/proof/NOPE")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(missing_buoy.status(), StatusCode::NOT_FOUND);

    // Lighthouses & Reefs & Ping Currents & Geographic Account events
    let lighthouses = app
        .clone()
        .oneshot(
            Request::get("/v1/lighthouses")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(lighthouses.status(), StatusCode::OK);
    assert!(!body_json(lighthouses).await.as_array().unwrap().is_empty());

    let bad_lh = app
        .clone()
        .oneshot(
            Request::post("/v1/lighthouses/LH-NONE/dock")
                .header("content-type", "application/json")
                .header("x-api-key", "test-api-key")
                .body(Body::from(
                    r#"{"vessel_ref":"MMSI-1","drop_kind":"vessel_arrival","payload_digest_hex":"abcd"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_lh.status(), StatusCode::NOT_FOUND);

    let currents = app
        .clone()
        .oneshot(
            Request::get("/v1/ping/currents")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(currents.status(), StatusCode::OK);
    assert_eq!(body_json(currents).await.as_array().unwrap().len(), 1);

    let acct_unauth = app
        .clone()
        .oneshot(
            Request::post("/v1/accounts/events")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"media_url_or_title":"cam-1","payload_digest_hex":"deadbeef"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(acct_unauth.status(), StatusCode::UNAUTHORIZED);

    let acct_ok = app
        .clone()
        .oneshot(
            Request::post("/v1/accounts/events")
                .header("content-type", "application/json")
                .header("x-account-key", "acct-secret-1")
                .body(Body::from(
                    r#"{"media_url_or_title":"cam-1","payload_digest_hex":"deadbeef"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(acct_ok.status(), StatusCode::ACCEPTED);
    assert_eq!(body_json(acct_ok).await["accepted"], true);

    // Reefs listing & Fish validation/404 & Insights auth
    let reefs = app
        .clone()
        .oneshot(Request::get("/v1/reefs").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(reefs.status(), StatusCode::OK);

    let bad_fish = app
        .clone()
        .oneshot(
            Request::get("/v1/fish/not-64-hex/snapshots")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_fish.status(), StatusCode::BAD_REQUEST);

    let missing_fish = app
        .clone()
        .oneshot(
            Request::get(format!("/v1/fish/{}/profile", "c".repeat(64)))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(missing_fish.status(), StatusCode::NOT_FOUND);

    let unauth_heatmap = app
        .clone()
        .oneshot(
            Request::get("/v1/insights/heatmap")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(unauth_heatmap.status(), StatusCode::UNAUTHORIZED);

    // Wrong-scope commercial API key rejected on insights
    let wrong_scope_resp = app
        .clone()
        .oneshot(
            Request::post("/v1/data/api-keys")
                .header("content-type", "application/json")
                .header("x-api-key", "test-api-key")
                .body(Body::from(
                    r#"{"client_name":"LimitedClient","scopes":["other_scope"]}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(wrong_scope_resp.status(), StatusCode::CREATED);
    let wrong_scope_key: IssuedApiKeyResponse =
        serde_json::from_value(body_json(wrong_scope_resp).await).unwrap();

    let denied_top = app
        .clone()
        .oneshot(
            Request::get("/v1/insights/top-places?lat=20.6597&lon=-103.3496")
                .header("x-api-key", &wrong_scope_key.api_key_once)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(denied_top.status(), StatusCode::UNAUTHORIZED);

    // Forge pick by buoy_id, invalid token rejection, unknown buoy 404, and SLIP-0010 Ed25519 finalize
    let sess = app
        .clone()
        .oneshot(
            Request::post("/v1/forge/session")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(sess.status(), StatusCode::CREATED);
    let sess_json = body_json(sess).await;
    let sid = sess_json["session_id"].as_str().unwrap();
    let token = sess_json["session_token"].as_str().unwrap();

    let bad_tok = app
        .clone()
        .oneshot(
            Request::post(format!("/v1/forge/{sid}/pick"))
                .header("content-type", "application/json")
                .header("x-forge-token", "wrong-token")
                .body(Body::from(r#"{"buoy_id":"NDBC-46026"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_tok.status(), StatusCode::UNAUTHORIZED);

    let unknown_buoy = app
        .clone()
        .oneshot(
            Request::post(format!("/v1/forge/{sid}/pick"))
                .header("content-type", "application/json")
                .header("x-forge-token", token)
                .body(Body::from(r#"{"buoy_id":"NDBC-DOES-NOT-EXIST"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(unknown_buoy.status(), StatusCode::NOT_FOUND);

    let buoy_pick = app
        .clone()
        .oneshot(
            Request::post(format!("/v1/forge/{sid}/pick"))
                .header("content-type", "application/json")
                .header("x-forge-token", token)
                .body(Body::from(r#"{"buoy_id":"NDBC-46026"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(buoy_pick.status(), StatusCode::OK);
    assert_eq!(body_json(buoy_pick).await["total_picks"], 1);

    let ed_fin = app
        .clone()
        .oneshot(
            Request::post(format!("/v1/forge/{sid}/finalize"))
                .header("content-type", "application/json")
                .header("x-forge-token", token)
                .body(Body::from(
                    r#"{"format":"ed25519","derivation_path":"m/44'/0'/0'"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(ed_fin.status(), StatusCode::OK);
    let ed_env: DerivedKeyEnvelope = serde_json::from_value(body_json(ed_fin).await).unwrap();
    assert_eq!(ed_env.format, KeyFormat::Ed25519);
    assert!(ed_env.public_key_hex.is_some());

    // FaceCheck error paths: bad HMAC (401), replay (409), PII rejection (422)
    let now_fc = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let valid_fc_body = format!(
        r#"{{"fish_id":"{}","event_kind":"heartbeat","event_hash":"fc-sec-1","occurred_at_ms":{}}}"#,
        "d".repeat(64),
        now_fc * 1000
    );
    let bad_sig_resp = app
        .clone()
        .oneshot(
            Request::post("/v1/ingest/facecheck/pulse")
                .header("content-type", "application/json")
                .header("x-facecheck-key-id", "fc-test")
                .header("x-facecheck-timestamp", now_fc.to_string())
                .header("x-facecheck-signature", "00".repeat(32))
                .body(Body::from(valid_fc_body.clone()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_sig_resp.status(), StatusCode::UNAUTHORIZED);

    let ok_sig = sign_facecheck("test-fc-secret", now_fc, &valid_fc_body);
    let first_fc = app
        .clone()
        .oneshot(
            Request::post("/v1/ingest/facecheck/pulse")
                .header("content-type", "application/json")
                .header("x-facecheck-key-id", "fc-test")
                .header("x-facecheck-timestamp", now_fc.to_string())
                .header("x-facecheck-signature", ok_sig.clone())
                .body(Body::from(valid_fc_body.clone()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(first_fc.status(), StatusCode::ACCEPTED);

    let replay_fc = app
        .clone()
        .oneshot(
            Request::post("/v1/ingest/facecheck/pulse")
                .header("content-type", "application/json")
                .header("x-facecheck-key-id", "fc-test")
                .header("x-facecheck-timestamp", now_fc.to_string())
                .header("x-facecheck-signature", ok_sig)
                .body(Body::from(valid_fc_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(replay_fc.status(), StatusCode::CONFLICT);

    let pii_body = format!(
        r#"{{"fish_id":"{}","event_kind":"heartbeat","event_hash":"fc-sec-pii","occurred_at_ms":{},"full_name":"Jane Doe"}}"#,
        "d".repeat(64),
        now_fc * 1000
    );
    let pii_sig = sign_facecheck("test-fc-secret", now_fc, &pii_body);
    let pii_resp = app
        .oneshot(
            Request::post("/v1/ingest/facecheck/pulse")
                .header("content-type", "application/json")
                .header("x-facecheck-key-id", "fc-test")
                .header("x-facecheck-timestamp", now_fc.to_string())
                .header("x-facecheck-signature", pii_sig)
                .body(Body::from(pii_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(pii_resp.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn forge_and_derive_enforce_require_healthy_halted_and_auth_before_wave() {
    let state = AppState::new(AppConfig::in_memory_for_test()).unwrap();
    let _ = run_single_tick(&state, 1_700_000_030).await;
    let app = build_router(state.clone());

    // 1. Fresh engine starts in Degraded -> require_healthy=true on /v1/keys/derive returns 503 ENTROPY_HALTED
    let derive_degraded = app
        .clone()
        .oneshot(
            Request::post("/v1/keys/derive")
                .header("content-type", "application/json")
                .header("x-api-key", "test-api-key")
                .body(Body::from(
                    r#"{"lat":20.6597,"lon":-103.3496,"zoom":20.0,"format":"raw_seed","require_healthy":true}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(derive_degraded.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        body_json(derive_degraded).await["error_code"],
        "ENTROPY_HALTED"
    );

    // 2. Unauthenticated pick_digit must return 401 without leaking 404 BUOY_NOT_FOUND
    let sess = app
        .clone()
        .oneshot(
            Request::post("/v1/forge/session")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(sess.status(), StatusCode::CREATED);
    let sess_json = body_json(sess).await;
    let sid = sess_json["session_id"].as_str().unwrap();
    let token = sess_json["session_token"].as_str().unwrap();

    let missing_tok_unknown_buoy = app
        .clone()
        .oneshot(
            Request::post(format!("/v1/forge/{sid}/pick"))
                .header("content-type", "application/json")
                .body(Body::from(r#"{"buoy_id":"NDBC-DOES-NOT-EXIST"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(missing_tok_unknown_buoy.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        body_json(missing_tok_unknown_buoy).await["error_code"],
        "INVALID_SIGNATURE"
    );

    let bad_tok_unknown_buoy = app
        .clone()
        .oneshot(
            Request::post(format!("/v1/forge/{sid}/pick"))
                .header("content-type", "application/json")
                .header("x-forge-token", "wrong-token")
                .body(Body::from(r#"{"buoy_id":"NDBC-DOES-NOT-EXIST"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_tok_unknown_buoy.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        body_json(bad_tok_unknown_buoy).await["error_code"],
        "INVALID_SIGNATURE"
    );

    // 3. Valid pick, then /v1/forge/{id}/finalize with require_healthy=true on Degraded -> 503 ENTROPY_HALTED
    let pick_ok = app
        .clone()
        .oneshot(
            Request::post(format!("/v1/forge/{sid}/pick"))
                .header("content-type", "application/json")
                .header("x-forge-token", token)
                .body(Body::from(r#"{"lat":20.6597,"lon":-103.3496,"zoom":15.5}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(pick_ok.status(), StatusCode::OK);

    let fin_req_healthy = app
        .clone()
        .oneshot(
            Request::post(format!("/v1/forge/{sid}/finalize"))
                .header("content-type", "application/json")
                .header("x-forge-token", token)
                .body(Body::from(r#"{"format":"raw_seed","require_healthy":true}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(fin_req_healthy.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        body_json(fin_req_healthy).await["error_code"],
        "ENTROPY_HALTED"
    );

    // Session was preserved on 503 so finalizing with require_healthy=false still succeeds while Degraded
    let fin_degraded_ok = app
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
    assert_eq!(fin_degraded_ok.status(), StatusCode::OK);

    // 4. Transition to Halted -> /v1/forge/{id}/finalize fails closed with 503 ENTROPY_HALTED even with require_healthy=false
    let sess2 = app
        .clone()
        .oneshot(
            Request::post("/v1/forge/session")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(sess2.status(), StatusCode::CREATED);
    let sess2_json = body_json(sess2).await;
    let sid2 = sess2_json["session_id"].as_str().unwrap();
    let tok2 = sess2_json["session_token"].as_str().unwrap();

    let pick2 = app
        .clone()
        .oneshot(
            Request::post(format!("/v1/forge/{sid2}/pick"))
                .header("content-type", "application/json")
                .header("x-forge-token", tok2)
                .body(Body::from(r#"{"buoy_id":"NDBC-46026"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(pick2.status(), StatusCode::OK);

    state.wave.lock().await.set_os_rng_ok(false);
    let _ = run_single_tick(&state, 1_700_000_031).await;

    let fin_halted = app
        .oneshot(
            Request::post(format!("/v1/forge/{sid2}/finalize"))
                .header("content-type", "application/json")
                .header("x-forge-token", tok2)
                .body(Body::from(r#"{"format":"raw_seed"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(fin_halted.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body_json(fin_halted).await["error_code"], "ENTROPY_HALTED");
}

#[tokio::test]
async fn full_ingest_queue_returns_503_without_burning_facecheck_anti_replay() {
    let state = AppState::new(AppConfig::in_memory_for_test()).unwrap();
    state
        .store
        .lock()
        .await
        .upsert_geographic_account(
            "acct-full-q",
            "Queue Full Test",
            20.66,
            -103.35,
            &sha256_hex("acct-full-secret"),
        )
        .unwrap();
    let app = build_router(state.clone());

    // Fill bounded ingest channel (capacity 4096) without running ticker
    while state
        .ingest_tx
        .try_send(digitalterrakey_ingestors::IngestMessage::Tide(TideEvent {
            source_kind: TideSourceKind::Gdelt,
            source_id: "fill".into(),
            lat: None,
            lon: None,
            fetched_at_ns: 1,
            fragment: TwoCharFragment::new('0', 'a').unwrap(),
        }))
        .is_ok()
    {}

    // FaceCheck must fail with 503 INGEST_QUEUE_FULL before recording event_hash in seen_hashes
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let fc_body = format!(
        r#"{{"fish_id":"{}","event_kind":"birth","identity_tier":"kyc_id_verified","event_hash":"fc-queue-full-1","occurred_at_ms":{}}}"#,
        "e".repeat(64),
        now * 1000
    );
    let sig = sign_facecheck("test-fc-secret", now, &fc_body);

    let fc_full = app
        .clone()
        .oneshot(
            Request::post("/v1/ingest/facecheck/pulse")
                .header("content-type", "application/json")
                .header("x-facecheck-key-id", "fc-test")
                .header("x-facecheck-timestamp", now.to_string())
                .header("x-facecheck-signature", sig.clone())
                .body(Body::from(fc_body.clone()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(fc_full.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body_json(fc_full).await["error_code"], "INGEST_QUEUE_FULL");

    // Other ingest producers must also return 503 INGEST_QUEUE_FULL instead of silently dropping
    let dock_full = app
        .clone()
        .oneshot(
            Request::post("/v1/lighthouses/LH-MXZLO/dock")
                .header("content-type", "application/json")
                .header("x-api-key", "test-api-key")
                .body(Body::from(
                    r#"{"vessel_ref":"MMSI-FULL","drop_kind":"vessel_arrival","payload_digest_hex":"abcd"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(dock_full.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        body_json(dock_full).await["error_code"],
        "INGEST_QUEUE_FULL"
    );

    let acct_full = app
        .clone()
        .oneshot(
            Request::post("/v1/accounts/events")
                .header("content-type", "application/json")
                .header("x-account-key", "acct-full-secret")
                .body(Body::from(
                    r#"{"media_url_or_title":"cam-full","payload_digest_hex":"deadbeef"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(acct_full.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        body_json(acct_full).await["error_code"],
        "INGEST_QUEUE_FULL"
    );

    let hp_full = app
        .clone()
        .oneshot(
            Request::post("/v1/threat/honeypot")
                .header("content-type", "application/json")
                .header("x-api-key", "test-api-key")
                .body(Body::from(
                    r#"{"sensor_id":"hp-full","region_name":"MX-West","lat":20.66,"lon":-103.35,"attack_vector":"scan","payload_digest_hex":"abcd","severity":"high"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(hp_full.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body_json(hp_full).await["error_code"], "INGEST_QUEUE_FULL");
    assert!(state
        .store
        .lock()
        .await
        .list_kraken_alerts(None, true)
        .unwrap()
        .is_empty());

    let probe_full = app
        .clone()
        .oneshot(
            Request::post("/v1/probe/scan")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"lat":20.6597,"lon":-103.3496,"zoom":22.0,"radius_m":500,"discovered_places":[{"place_id":"poi-q-1","name":"Queue Full Cafe","lat":20.6598,"lon":-103.3495,"has_website":false,"has_app":false}]}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(probe_full.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        body_json(probe_full).await["error_code"],
        "INGEST_QUEUE_FULL"
    );
    assert!(
        state
            .store
            .lock()
            .await
            .list_reefs(None, None, None)
            .unwrap()
            .is_empty(),
        "probe_scan must check ingest capacity before writing discovered_places to SQLite"
    );

    // Free one slot in the queue and retry the same FaceCheck payload — must succeed with 202 (not 409)
    {
        let mut rx_guard = state.ingest_rx.lock().await;
        let rx = rx_guard.as_mut().expect("ingest_rx alive");
        assert!(rx.try_recv().is_ok());
    }
    let fc_retry = app
        .oneshot(
            Request::post("/v1/ingest/facecheck/pulse")
                .header("content-type", "application/json")
                .header("x-facecheck-key-id", "fc-test")
                .header("x-facecheck-timestamp", now.to_string())
                .header("x-facecheck-signature", sig)
                .body(Body::from(fc_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(fc_retry.status(), StatusCode::ACCEPTED);
}

#[tokio::test]
async fn allow_anonymous_derive_only_bypasses_derive_and_admin_key_and_scoped_keys_enforce_isolation() {
    let mut cfg = AppConfig::in_memory_for_test();
    cfg.allow_anonymous_derive = true;
    cfg.admin_key_sha256 = Some(sha256_hex("test-admin-key"));

    let state = AppState::new(cfg).unwrap();
    let _ = run_single_tick(&state, 1_700_000_200).await;
    let app = build_router(state.clone());

    // 1. With allow_anonymous_derive = true, /v1/keys/derive succeeds anonymously
    let anon_derive = app
        .clone()
        .oneshot(
            Request::post("/v1/keys/derive")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"lat":20.6597,"lon":-103.3496,"zoom":20.0,"format":"raw_seed"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(anon_derive.status(), StatusCode::OK);

    // 2. ALL other privileged endpoints STILL fail with 401 UNAUTHORIZED without x-api-key
    let anon_issue = app
        .clone()
        .oneshot(
            Request::post("/v1/data/api-keys")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"client_name":"X","scopes":["keys"]}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(anon_issue.status(), StatusCode::UNAUTHORIZED);

    let anon_honeypot = app
        .clone()
        .oneshot(
            Request::post("/v1/threat/honeypot")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"sensor_id":"hp-1","region_name":"MX","lat":20.66,"lon":-103.35,"attack_vector":"scan","payload_digest_hex":"abcd","severity":"high"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(anon_honeypot.status(), StatusCode::UNAUTHORIZED);

    let anon_sim = app
        .clone()
        .oneshot(
            Request::post("/v1/threat/kraken/simulate")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"region_name":"Atlantic","lat":45.0,"lon":-30.0,"radius_km":500,"severity":"high","summary":"drill"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(anon_sim.status(), StatusCode::UNAUTHORIZED);

    let anon_dock = app
        .clone()
        .oneshot(
            Request::post("/v1/lighthouses/LH-MXZLO/dock")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"vessel_ref":"MMSI-1","drop_kind":"vessel_arrival","payload_digest_hex":"abcd"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(anon_dock.status(), StatusCode::UNAUTHORIZED);

    let anon_top = app
        .clone()
        .oneshot(
            Request::get("/v1/insights/top-places?lat=20.6597&lon=-103.3496")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(anon_top.status(), StatusCode::UNAUTHORIZED);

    let anon_hm = app
        .clone()
        .oneshot(
            Request::get("/v1/insights/heatmap")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(anon_hm.status(), StatusCode::UNAUTHORIZED);

    // 3. DIGITALTERRAKEY_ADMIN_KEY separation: regular API key is rejected on /v1/data/api-keys,
    //    while admin key succeeds and regular API key still works on non-admin routes.
    let api_key_issue = app
        .clone()
        .oneshot(
            Request::post("/v1/data/api-keys")
                .header("content-type", "application/json")
                .header("x-api-key", "test-api-key")
                .body(Body::from(r#"{"client_name":"Blocked","scopes":["keys"]}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(api_key_issue.status(), StatusCode::UNAUTHORIZED);

    let api_key_dock = app
        .clone()
        .oneshot(
            Request::post("/v1/lighthouses/LH-MXZLO/dock")
                .header("content-type", "application/json")
                .header("x-api-key", "test-api-key")
                .body(Body::from(
                    r#"{"vessel_ref":"MMSI-API","drop_kind":"vessel_arrival","payload_digest_hex":"abcd"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(api_key_dock.status(), StatusCode::ACCEPTED);

    let keys_issue = app
        .clone()
        .oneshot(
            Request::post("/v1/data/api-keys")
                .header("content-type", "application/json")
                .header("x-api-key", "test-admin-key")
                .body(Body::from(
                    r#"{"client_name":"KeysClient","scopes":["keys"]}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(keys_issue.status(), StatusCode::CREATED);
    let keys_issued: IssuedApiKeyResponse = serde_json::from_value(body_json(keys_issue).await).unwrap();

    let hp_issue = app
        .clone()
        .oneshot(
            Request::post("/v1/data/api-keys")
                .header("content-type", "application/json")
                .header("x-api-key", "test-admin-key")
                .body(Body::from(
                    r#"{"client_name":"HoneypotClient","scopes":["honeypot_alerts"]}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(hp_issue.status(), StatusCode::CREATED);
    let hp_issued: IssuedApiKeyResponse = serde_json::from_value(body_json(hp_issue).await).unwrap();

    // 4. Test scoped SQLite keys with allow_anonymous_derive = false
    let mut strict_cfg = AppConfig::in_memory_for_test();
    strict_cfg.allow_anonymous_derive = false;
    strict_cfg.admin_key_sha256 = Some(sha256_hex("test-admin-key"));
    let strict_state = AppState::new(strict_cfg).unwrap();
    {
        let store = strict_state.store.lock().await;
        store
            .insert_api_key_hash(
                "k-keys",
                "KeysClient",
                &sha256_hex(&keys_issued.api_key_once),
                &["keys".into()],
                1000,
            )
            .unwrap();
        store
            .insert_api_key_hash(
                "k-hp",
                "HoneypotClient",
                &sha256_hex(&hp_issued.api_key_once),
                &["honeypot_alerts".into()],
                1000,
            )
            .unwrap();
    }
    let _ = run_single_tick(&strict_state, 1_700_000_201).await;
    let strict_app = build_router(strict_state);

    // "keys" scope works on /v1/keys/derive, rejected on honeypot/insights/admin/dock
    let derive_with_scope = strict_app
        .clone()
        .oneshot(
            Request::post("/v1/keys/derive")
                .header("content-type", "application/json")
                .header("x-api-key", &keys_issued.api_key_once)
                .body(Body::from(
                    r#"{"lat":20.6597,"lon":-103.3496,"zoom":20.0,"format":"raw_seed"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(derive_with_scope.status(), StatusCode::OK);

    let keys_scope_on_hp = strict_app
        .clone()
        .oneshot(
            Request::post("/v1/threat/honeypot")
                .header("content-type", "application/json")
                .header("x-api-key", &keys_issued.api_key_once)
                .body(Body::from(
                    r#"{"sensor_id":"hp-1","region_name":"MX","lat":20.66,"lon":-103.35,"attack_vector":"scan","payload_digest_hex":"abcd","severity":"high"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(keys_scope_on_hp.status(), StatusCode::UNAUTHORIZED);

    // "honeypot_alerts" scope works on /v1/threat/honeypot, rejected on derive/insights/admin
    let hp_with_scope = strict_app
        .clone()
        .oneshot(
            Request::post("/v1/threat/honeypot")
                .header("content-type", "application/json")
                .header("x-api-key", &hp_issued.api_key_once)
                .body(Body::from(
                    r#"{"sensor_id":"hp-1","region_name":"MX","lat":20.66,"lon":-103.35,"attack_vector":"scan","payload_digest_hex":"abcd","severity":"high"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(hp_with_scope.status(), StatusCode::ACCEPTED);

    let hp_scope_on_derive = strict_app
        .clone()
        .oneshot(
            Request::post("/v1/keys/derive")
                .header("content-type", "application/json")
                .header("x-api-key", &hp_issued.api_key_once)
                .body(Body::from(
                    r#"{"lat":20.6597,"lon":-103.3496,"zoom":20.0,"format":"raw_seed"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(hp_scope_on_derive.status(), StatusCode::UNAUTHORIZED);

    let hp_scope_on_admin = strict_app
        .oneshot(
            Request::post("/v1/data/api-keys")
                .header("content-type", "application/json")
                .header("x-api-key", &hp_issued.api_key_once)
                .body(Body::from(r#"{"client_name":"X","scopes":["keys"]}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(hp_scope_on_admin.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn forge_session_pick_and_probe_scan_enforce_dos_bounds() {
    use digitalterrakey_server::routes::forge::{MAX_FORGE_PICKS, MAX_FORGE_SESSIONS};
    use digitalterrakey_server::routes::public::MAX_PROBE_DISCOVERED_PLACES;

    let state = AppState::new(AppConfig::in_memory_for_test()).unwrap();
    let _ = run_single_tick(&state, 1_700_000_300).await;
    let app = build_router(state.clone());

    // 1. Forge per-session pick cap (MAX_FORGE_PICKS = 64 -> 65th returns 429 RATE_LIMITED)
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
    let sess_json = body_json(sess_resp).await;
    let sid = sess_json["session_id"].as_str().unwrap().to_string();
    let tok = sess_json["session_token"].as_str().unwrap().to_string();

    for _ in 0..MAX_FORGE_PICKS {
        let pick = app
            .clone()
            .oneshot(
                Request::post(format!("/v1/forge/{sid}/pick"))
                    .header("content-type", "application/json")
                    .header("x-forge-token", &tok)
                    .body(Body::from(r#"{"buoy_id":"NDBC-46026"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(pick.status(), StatusCode::OK);
    }
    let pick_over = app
        .clone()
        .oneshot(
            Request::post(format!("/v1/forge/{sid}/pick"))
                .header("content-type", "application/json")
                .header("x-forge-token", &tok)
                .body(Body::from(r#"{"buoy_id":"NDBC-46026"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(pick_over.status(), StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(body_json(pick_over).await["error_code"], "RATE_LIMITED");

    // 2. Forge concurrent session cap (MAX_FORGE_SESSIONS = 1024 -> 1025th returns 429 RATE_LIMITED)
    for _ in 1..MAX_FORGE_SESSIONS {
        let r = app
            .clone()
            .oneshot(
                Request::post("/v1/forge/session")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::CREATED);
    }
    let sess_over = app
        .clone()
        .oneshot(
            Request::post("/v1/forge/session")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(sess_over.status(), StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(body_json(sess_over).await["error_code"], "RATE_LIMITED");

    // Expiring one session frees capacity on next create_session
    {
        let mut sessions = state.forge_sessions.lock().await;
        if let Some(first) = sessions.values_mut().next() {
            first.expires_at_sec = 0;
        }
    }
    let sess_after_purge = app
        .clone()
        .oneshot(
            Request::post("/v1/forge/session")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(sess_after_purge.status(), StatusCode::CREATED);

    // 3. probe_scan rejects > 50 discovered_places with 400 PAYLOAD_TOO_LARGE
    let too_many_places: Vec<Value> = (0..=MAX_PROBE_DISCOVERED_PLACES)
        .map(|i| {
            serde_json::json!({
                "place_id": format!("poi-over-{i}"),
                "name": format!("Place {i}"),
                "lat": 20.6597 + (i as f64) * 0.0001,
                "lon": -103.3496,
                "has_website": false,
                "has_app": false
            })
        })
        .collect();
    let probe_over = app
        .clone()
        .oneshot(
            Request::post("/v1/probe/scan")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "lat": 20.6597,
                        "lon": -103.3496,
                        "zoom": 22.0,
                        "radius_m": 50000.0,
                        "discovered_places": too_many_places
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(probe_over.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        body_json(probe_over).await["error_code"],
        "PAYLOAD_TOO_LARGE"
    );

    // 4. probe_scan with 10 matching places returns 10 signed beacons but emits at most 1 TideEvent
    let ten_places: Vec<Value> = (0..10)
        .map(|i| {
            serde_json::json!({
                "place_id": format!("poi-cap-{i}"),
                "name": format!("Cap Place {i}"),
                "lat": 20.6597 + (i as f64) * 0.0001,
                "lon": -103.3496,
                "has_website": false,
                "has_app": false
            })
        })
        .collect();
    let probe_ok = app
        .oneshot(
            Request::post("/v1/probe/scan")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "lat": 20.6597,
                        "lon": -103.3496,
                        "zoom": 22.0,
                        "radius_m": 50000.0,
                        "discovered_places": ten_places
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(probe_ok.status(), StatusCode::OK);
    let scan_resp: ProbeScanResponse = serde_json::from_value(body_json(probe_ok).await).unwrap();
    assert_eq!(scan_resp.places.len(), 10);
    assert_eq!(scan_resp.places[0].place_id, "poi-cap-0");

    let mut emitted = Vec::new();
    if let Some(mut rx) = state.ingest_rx.lock().await.take() {
        while let Ok(msg) = rx.try_recv() {
            emitted.push(msg);
        }
    }
    assert_eq!(emitted.len(), 1, "probe_scan must emit at most 1 TideEvent");
    match &emitted[0] {
        digitalterrakey_ingestors::IngestMessage::Tide(ev) => {
            assert_eq!(ev.source_kind, TideSourceKind::PlayerProbe);
            assert_eq!(ev.source_id, "poi-cap-0");
        }
        other => panic!("expected TideEvent, got {other:?}"),
    }
}

#[tokio::test]
async fn zero_db_streaming_mode_serves_genesis_catalog_snapshot_and_beacons_with_zero_public_pulses_rows() {
    use digitalterrakey_server::catalog::verify_signed_catalog;
    use digitalterrakey_server::routes::public::GenesisStatusResponse;

    // 1. Default AppConfig::from_lookup enforces zero-DB streaming (archive_pulses_to_sqlite = false)
    let default_cfg = AppConfig::from_lookup(|_| None).unwrap();
    assert_eq!(default_cfg.world_id, "DTK-W01");
    assert_eq!(default_cfg.catalog_path, "digitalterrakey_catalog.db");
    assert!(!default_cfg.archive_pulses_to_sqlite);

    // 2. Configure temp disk SQLite files with archive_pulses_to_sqlite = false
    let uid = uuid::Uuid::new_v4();
    let db_path = std::env::temp_dir().join(format!("dtk-zero-db-pulses-{uid}.db"));
    let cat_path = std::env::temp_dir().join(format!("dtk-zero-db-catalog-{uid}.db"));
    let mut cfg = AppConfig::from_lookup(|k| match k {
        "DIGITALTERRAKEY_WORLD_ID" => Some("DTK-W01".into()),
        "DIGITALTERRAKEY_GENESIS_UNIX_SEC" => Some("1796600000".into()),
        "DIGITALTERRAKEY_BEACON_SEED_HEX" => Some("4d".repeat(32)),
        "DIGITALTERRAKEY_DB_PATH" => Some(db_path.to_string_lossy().into_owned()),
        "DIGITALTERRAKEY_CATALOG_PATH" => Some(cat_path.to_string_lossy().into_owned()),
        "DIGITALTERRAKEY_ENABLE_LIVE_INGESTORS" => Some("false".into()),
        _ => None,
    })
    .unwrap();
    assert!(!cfg.archive_pulses_to_sqlite);
    assert_eq!(cfg.genesis_unix_sec, 1_796_600_000);
    cfg.api_key_sha256_hashes.insert(sha256_hex("test-api-key"));

    let state = AppState::new(cfg).unwrap();
    let app = build_router(state.clone());
    let pub_key_hex = state.signer.public_key_hex();

    // 3. Before first tick: /v1/stream/snapshot & /v1/beacon/latest return 404 NO_PULSE_YET;
    //    /v1/genesis and /v1/catalog/v1 succeed immediately.
    let pre_snap = app
        .clone()
        .oneshot(
            Request::get("/v1/stream/snapshot")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(pre_snap.status(), StatusCode::NOT_FOUND);
    assert_eq!(body_json(pre_snap).await["error_code"], "NO_PULSE_YET");

    let pre_latest = app
        .clone()
        .oneshot(
            Request::get("/v1/beacon/latest")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(pre_latest.status(), StatusCode::NOT_FOUND);
    assert_eq!(body_json(pre_latest).await["error_code"], "NO_PULSE_YET");

    let pre_genesis = app
        .clone()
        .oneshot(Request::get("/v1/genesis").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(pre_genesis.status(), StatusCode::OK);
    let pre_gen_resp: GenesisStatusResponse =
        serde_json::from_value(body_json(pre_genesis).await).unwrap();
    assert_eq!(pre_gen_resp.genesis.world_id, "DTK-W01");
    assert_eq!(pre_gen_resp.genesis.genesis_unix_sec, 1_796_600_000);
    assert_eq!(pre_gen_resp.genesis.beacon_pubkey_hex, pub_key_hex);
    assert_eq!(pre_gen_resp.existence_seq, 0);
    assert_eq!(pre_gen_resp.retained_ring_pulses, 0);

    let catalog_resp = app
        .clone()
        .oneshot(Request::get("/v1/catalog/v1").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(catalog_resp.status(), StatusCode::OK);
    let manifest: SignedCatalogManifest =
        serde_json::from_value(body_json(catalog_resp).await).unwrap();
    assert_eq!(manifest.payload.catalog_version, DTK_CATALOG_VERSION);
    verify_signed_catalog(&manifest, &pub_key_hex).unwrap();

    // 4. Advance 3 ticks with a FaceCheck bio heartbeat in RAM
    let _ = run_single_tick(&state, 1_796_600_000).await;
    {
        let mut wave = state.wave.lock().await;
        wave.push_bio_event(BioPulseTickEvent {
            fish_id: "f".repeat(64),
            event_kind: FaceCheckEventKind::Birth,
            identity_tier: IdentityTier::KycIdVerified,
            is_master: true,
            consumed_fish_id: None,
            peer_is_master: None,
            peer_born_at_ms: None,
            fragment: TwoCharFragment::new('7', 'c').unwrap(),
            coarse_region: Some(CoarseRegion {
                lat: 20.66,
                lon: -103.35,
                precision_km: 10.0,
            }),
            occurred_at_ms: 1_796_600_002_000,
        });
    }
    let _ = run_single_tick(&state, 1_796_600_001).await;
    let tick2 = run_single_tick(&state, 1_796_600_002).await;

    // 5. Verify /v1/genesis, /v1/stream/snapshot, /v1/beacon/latest, /v1/beacon/{tick},
    //    and /v1/beacon/{tick}/proof/{buoy_id} ALL work purely from InMemoryRingSink in RAM
    let gen_resp = app
        .clone()
        .oneshot(Request::get("/v1/genesis").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(gen_resp.status(), StatusCode::OK);
    let gen_body: GenesisStatusResponse =
        serde_json::from_value(body_json(gen_resp).await).unwrap();
    assert_eq!(gen_body.existence_seq, 2);
    assert_eq!(gen_body.elapsed_since_genesis_sec, 2);
    assert_eq!(gen_body.retained_ring_pulses, 3);

    let snap_resp = app
        .clone()
        .oneshot(
            Request::get("/v1/stream/snapshot")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(snap_resp.status(), StatusCode::OK);
    let env: StreamDeltaEnvelope = serde_json::from_value(body_json(snap_resp).await).unwrap();
    assert_eq!(env.stream_schema, DTK_STREAM_SCHEMA_VERSION);
    assert_eq!(env.world_id, "DTK-W01");
    assert_eq!(env.genesis_unix_sec, 1_796_600_000);
    assert_eq!(env.existence_seq, 2);
    assert_eq!(env.elapsed_since_genesis_sec, 2);
    assert!(env.delta.active_buoys_count >= 8);
    assert_eq!(env.delta.active_fish_count, 1);
    assert_eq!(env.delta.active_school_delta.len(), 1);
    assert_eq!(
        env.delta.active_school_delta[0].pulse_state,
        FishPulseState::Active
    );
    assert_eq!(env.delta.active_school_delta[0].species_id, "facecheck_master");
    assert!(!env.delta.traveling_fragments.is_empty());
    verify_public_pulse(&env.pulse, &pub_key_hex).unwrap();

    let latest_resp = app
        .clone()
        .oneshot(
            Request::get("/v1/beacon/latest")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(latest_resp.status(), StatusCode::OK);
    let latest_pulse: PublicPulse = serde_json::from_value(body_json(latest_resp).await).unwrap();
    assert_eq!(latest_pulse.tick_unix_sec, 1_796_600_002);
    verify_public_pulse(&latest_pulse, &pub_key_hex).unwrap();

    let by_tick_resp = app
        .clone()
        .oneshot(
            Request::get("/v1/beacon/1796600001")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(by_tick_resp.status(), StatusCode::OK);
    let tick1_pulse: PublicPulse = serde_json::from_value(body_json(by_tick_resp).await).unwrap();
    assert_eq!(tick1_pulse.tick_unix_sec, 1_796_600_001);
    verify_public_pulse(&tick1_pulse, &pub_key_hex).unwrap();

    let buoy_id = &tick2.buoys[0].buoy_id;
    let proof_resp = app
        .oneshot(
            Request::get(format!("/v1/beacon/1796600002/proof/{buoy_id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(proof_resp.status(), StatusCode::OK);
    let proof: MerkleInclusionProof = serde_json::from_value(body_json(proof_resp).await).unwrap();
    assert!(verify_merkle_proof(&proof));

    drop(state);

    // 6. Verify 0 rows were written to SQLite `public_pulses`
    let conn = rusqlite::Connection::open(&db_path).unwrap();
    let row_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM public_pulses", [], |r| r.get(0))
        .unwrap();
    assert_eq!(
        row_count, 0,
        "zero-DB streaming mode must write 0 rows to public_pulses"
    );
    drop(conn);

    for p in [&db_path, &cat_path] {
        let _ = std::fs::remove_file(p);
        let _ = std::fs::remove_file(format!("{}-wal", p.display()));
        let _ = std::fs::remove_file(format!("{}-shm", p.display()));
    }
}

#[tokio::test]
async fn archive_mode_falls_back_to_sqlite_when_tick_rolls_off_sixty_second_ring() {
    let mut cfg = AppConfig::in_memory_for_test();
    cfg.archive_pulses_to_sqlite = true;
    let state = AppState::new(cfg).unwrap();
    let app = build_router(state.clone());

    let mut first_buoy_id = String::new();
    for offset in 0..65_i64 {
        let msg = run_single_tick(&state, 1_796_600_000 + offset).await;
        if offset == 0 {
            first_buoy_id = msg.buoys[0].buoy_id.clone();
        }
    }
    assert_eq!(state.ring.read().await.retained_pulse_count(), 60);
    assert!(state.ring.read().await.pulse_by_tick(1_796_600_000).is_none());

    // Tick 0 was evicted from the 60s RAM ring, so /v1/beacon/{tick} & proof fall back to SQLite
    let old_pulse_resp = app
        .clone()
        .oneshot(
            Request::get("/v1/beacon/1796600000")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(old_pulse_resp.status(), StatusCode::OK);

    let old_proof_resp = app
        .oneshot(
            Request::get(format!("/v1/beacon/1796600000/proof/{first_buoy_id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(old_proof_resp.status(), StatusCode::OK);
    let old_proof: MerkleInclusionProof =
        serde_json::from_value(body_json(old_proof_resp).await).unwrap();
    assert!(verify_merkle_proof(&old_proof));
}

#[tokio::test]
async fn live_tcp_primary_to_verifying_relay_e2e_verifies_catalog_and_rejects_tampered_pulses() {
    use digitalterrakey_crypto::BeaconSigner;
    use digitalterrakey_server::catalog::verify_signed_catalog;
    use digitalterrakey_server::relay::{derive_ws_stream_url, spawn_relay_loop};
    use digitalterrakey_server::routes::public::GenesisStatusResponse;
    use digitalterrakey_server::state::NodeMode;
    use futures_util::StreamExt;
    use tokio_tungstenite::connect_async;

    // 1. Start live Primary node on ephemeral TCP port 127.0.0.1:0 (zero-DB streaming)
    let mut primary_cfg = AppConfig::from_lookup(|k| match k {
        "DIGITALTERRAKEY_WORLD_ID" => Some("DTK-W01".into()),
        "DIGITALTERRAKEY_GENESIS_UNIX_SEC" => Some("1796600000".into()),
        "DIGITALTERRAKEY_BEACON_SEED_HEX" => Some("33".repeat(32)),
        "DIGITALTERRAKEY_CATALOG_PATH" => Some(":memory:".into()),
        "DIGITALTERRAKEY_DB_PATH" => Some(":memory:".into()),
        "DIGITALTERRAKEY_ENABLE_LIVE_INGESTORS" => Some("false".into()),
        _ => None,
    })
    .unwrap();
    primary_cfg.api_key_sha256_hashes.insert(sha256_hex("test-api-key"));
    assert_eq!(primary_cfg.node_mode, NodeMode::Primary);

    let primary_state = AppState::new(primary_cfg).unwrap();
    let primary_pubkey = primary_state.signer.public_key_hex();
    let primary_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let primary_addr = primary_listener.local_addr().unwrap();
    let primary_base = format!("http://{primary_addr}");
    let primary_srv = tokio::spawn({
        let state = primary_state.clone();
        async move {
            let _ = axum::serve(primary_listener, build_router(state)).await;
        }
    });

    // 2. Start live Verifying Relay node with its own distinct random beacon_seed
    let relay_cfg = AppConfig::from_lookup(|k| match k {
        "DIGITALTERRAKEY_NODE_MODE" => Some("relay".into()),
        "DIGITALTERRAKEY_UPSTREAM_URL" => Some(primary_base.clone()),
        "DIGITALTERRAKEY_EXPECTED_BEACON_PUBKEY_HEX" => Some(primary_pubkey.clone()),
        "DIGITALTERRAKEY_ENABLE_LIVE_INGESTORS" => Some("false".into()),
        "DIGITALTERRAKEY_CATALOG_PATH" => Some(":memory:".into()),
        "DIGITALTERRAKEY_DB_PATH" => Some(":memory:".into()),
        _ => None,
    })
    .unwrap();
    assert_eq!(relay_cfg.node_mode, NodeMode::Relay);
    assert_eq!(relay_cfg.upstream_url.as_deref(), Some(primary_base.as_str()));

    let relay_state = AppState::new(relay_cfg).unwrap();
    assert_ne!(
        relay_state.signer.public_key_hex(),
        primary_pubkey,
        "relay uses its own random local key and must verify primary's pubkey instead"
    );

    let relay_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let relay_addr = relay_listener.local_addr().unwrap();
    let relay_base = format!("http://{relay_addr}");
    let relay_srv = tokio::spawn({
        let state = relay_state.clone();
        async move {
            let _ = axum::serve(relay_listener, build_router(state)).await;
        }
    });
    let relay_loop = spawn_relay_loop(relay_state.clone(), primary_base.clone());

    // Wait until relay connects to primary WS /v1/stream and caches verified catalog
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            if primary_state.stream_tx.receiver_count() >= 1
                && relay_state.upstream_catalog.read().await.is_some()
            {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("relay connected to primary WS and verified catalog");

    // 3. Emit ticks 1 & 2 on Primary and verify Relay ingests & serves matching pulses
    let msg1 = run_single_tick(&primary_state, 1_796_600_001).await;
    let msg2 = run_single_tick(&primary_state, 1_796_600_002).await;

    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .unwrap();

    let latest_pulse: PublicPulse = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            if let Ok(resp) = http.get(format!("{relay_base}/v1/beacon/latest")).send().await {
                if resp.status() == reqwest::StatusCode::OK {
                    let p: PublicPulse = resp.json().await.unwrap();
                    if p.tick_unix_sec == 1_796_600_002 {
                        break p;
                    }
                }
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("relay updated /v1/beacon/latest to tick 2");

    assert_eq!(latest_pulse.pulse_hash, msg2.pulse.pulse_hash);
    assert_eq!(latest_pulse.prev_pulse_hash, msg1.pulse.pulse_hash);
    assert_eq!(latest_pulse.signature_hex, msg2.pulse.signature_hex);
    verify_public_pulse(&latest_pulse, &primary_pubkey).unwrap();

    // Verify Relay HTTP endpoints reflect verified Primary genesis, catalog, snapshot, and discovery
    let relay_genesis: GenesisStatusResponse = http
        .get(format!("{relay_base}/v1/genesis"))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(relay_genesis.genesis.beacon_pubkey_hex, primary_pubkey);
    assert_eq!(relay_genesis.genesis.world_id, "DTK-W01");
    assert_eq!(relay_genesis.genesis.genesis_unix_sec, 1_796_600_000);
    assert_eq!(relay_genesis.retained_ring_pulses, 2);

    let relay_catalog: SignedCatalogManifest = http
        .get(format!("{relay_base}/v1/catalog/v1"))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    verify_signed_catalog(&relay_catalog, &primary_pubkey).unwrap();

    let relay_snapshot: StreamDeltaEnvelope = http
        .get(format!("{relay_base}/v1/stream/snapshot"))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(relay_snapshot.pulse.pulse_hash, msg2.pulse.pulse_hash);

    let relay_well_known: Value = http
        .get(format!("{relay_base}/.well-known/digitalterrakey.json"))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(
        relay_well_known["beacon_public_key_hex"].as_str(),
        Some(primary_pubkey.as_str())
    );

    // 4. Downstream WebSocket client connected to Relay WS /v1/stream receives verified tick 3
    let relay_ws_url = derive_ws_stream_url(&relay_base).unwrap();
    let (mut relay_ws, _) = connect_async(&relay_ws_url)
        .await
        .expect("connect WS to relay");
    tokio::time::timeout(Duration::from_secs(2), async {
        while relay_state.stream_tx.receiver_count() < 1 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();

    let msg3 = run_single_tick(&primary_state, 1_796_600_003).await;
    let ws_frame = tokio::time::timeout(Duration::from_secs(5), relay_ws.next())
        .await
        .expect("receive frame from relay WS")
        .expect("stream open")
        .expect("valid WS message");
    let forwarded: StreamTickMessage =
        serde_json::from_str(&ws_frame.into_text().unwrap()).unwrap();
    assert_eq!(forwarded.pulse.pulse_hash, msg3.pulse.pulse_hash);
    verify_public_pulse(&forwarded.pulse, &primary_pubkey).unwrap();

    // 5. Inject a 1-byte tampered pulse & wrong-signer pulse onto Primary stream -> Relay MUST reject both
    let mut tampered = msg3.clone();
    tampered.pulse.tick_unix_sec = 1_796_600_004;
    let flip = if tampered.pulse.pulse_hash.starts_with('0') {
        "1"
    } else {
        "0"
    };
    tampered.pulse.pulse_hash.replace_range(0..1, flip);
    let _ = primary_state.stream_tx.send(tampered);

    let rogue = BeaconSigner::from_seed([0x99_u8; 32]);
    let rogue_pulse = rogue.sign_pulse(
        1_796_600_004,
        [0u8; 32],
        [1u8; 32],
        [2u8; 32],
        EntropyHealth::Healthy,
        0,
        0,
        0,
    );
    let _ = primary_state.stream_tx.send(StreamTickMessage {
        pulse: rogue_pulse,
        buoys: vec![],
        active_waves: vec![],
        bio_events: vec![],
        maritime_events: vec![],
        kraken_alerts: vec![],
        basins: vec![],
        basins_merkle_root: String::new(),
    });

    // Emit legitimate tick 4 afterwards -> Relay must still chain smoothly from tick 3!
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(
        relay_state.ring.read().await.latest_pulse().unwrap().tick_unix_sec,
        1_796_600_003,
        "tampered and rogue-signed ticks must not enter relay ring"
    );

    let msg4 = run_single_tick(&primary_state, 1_796_600_004).await;
    let latest_after_tamper: PublicPulse = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let p: PublicPulse = http
                .get(format!("{relay_base}/v1/beacon/latest"))
                .send()
                .await
                .unwrap()
                .json()
                .await
                .unwrap();
            if p.tick_unix_sec == 1_796_600_004 {
                break p;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("relay accepted valid tick 4 chained from tick 3");
    assert_eq!(latest_after_tamper.pulse_hash, msg4.pulse.pulse_hash);

    // 6. Relay configured with mismatched DIGITALTERRAKEY_EXPECTED_BEACON_PUBKEY_HEX fails closed
    let wrong_pubkey = "f".repeat(64);
    let bad_pin_cfg = AppConfig::from_lookup(|k| match k {
        "DIGITALTERRAKEY_NODE_MODE" => Some("relay".into()),
        "DIGITALTERRAKEY_UPSTREAM_URL" => Some(primary_base.clone()),
        "DIGITALTERRAKEY_EXPECTED_BEACON_PUBKEY_HEX" => Some(wrong_pubkey.clone()),
        "DIGITALTERRAKEY_ENABLE_LIVE_INGESTORS" => Some("false".into()),
        "DIGITALTERRAKEY_CATALOG_PATH" => Some(":memory:".into()),
        "DIGITALTERRAKEY_DB_PATH" => Some(":memory:".into()),
        _ => None,
    })
    .unwrap();
    let bad_pin_state = AppState::new(bad_pin_cfg).unwrap();
    let bad_pin_loop = spawn_relay_loop(bad_pin_state.clone(), primary_base.clone());
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert!(bad_pin_state.upstream_catalog.read().await.is_none());
    assert!(bad_pin_state.ring.read().await.latest_pulse().is_none());
    let bad_pin_app = build_router(bad_pin_state.clone());
    for path in [
        "/v1/genesis",
        "/.well-known/digitalterrakey.json",
        "/v1/catalog/v1",
    ] {
        let resp = bad_pin_app
            .clone()
            .oneshot(Request::get(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body_json(resp).await["error_code"], "RELAY_NOT_SYNCED");
    }

    bad_pin_loop.abort();
    relay_loop.abort();
    relay_srv.abort();
    primary_srv.abort();
}

#[tokio::test]
async fn relay_mode_enforces_503_before_sync_and_403_read_only_on_mutations() {
    use digitalterrakey_server::state::NodeMode;

    let uid = uuid::Uuid::new_v4();
    let bogus_db = std::env::temp_dir().join(format!("dtk-relay-unused-{uid}.db"));
    let bogus_cat = std::env::temp_dir().join(format!("dtk-relay-unused-cat-{uid}.db"));

    let mut cfg = AppConfig::from_lookup(|k| match k {
        "DIGITALTERRAKEY_NODE_MODE" => Some("relay".into()),
        "DIGITALTERRAKEY_UPSTREAM_URL" => Some("http://127.0.0.1:9".into()),
        "DIGITALTERRAKEY_ARCHIVE_SQLITE" => Some("true".into()),
        "DIGITALTERRAKEY_DB_PATH" => Some(bogus_db.to_string_lossy().into_owned()),
        "DIGITALTERRAKEY_CATALOG_PATH" => Some(bogus_cat.to_string_lossy().into_owned()),
        "DIGITALTERRAKEY_ENABLE_LIVE_INGESTORS" => Some("false".into()),
        _ => None,
    })
    .unwrap();
    cfg.api_key_sha256_hashes.insert(sha256_hex("test-api-key"));
    assert_eq!(cfg.node_mode, NodeMode::Relay);

    let state = AppState::new(cfg).unwrap();
    assert!(
        !state.config.archive_pulses_to_sqlite,
        "relay mode must force archive_pulses_to_sqlite = false"
    );
    assert!(!bogus_db.exists(), "relay mode must never open disk db_path");
    assert!(
        !bogus_cat.exists(),
        "relay mode must never open disk catalog_path"
    );

    let app = build_router(state);

    // 1. Pre-sync relay must fail closed with 503 RELAY_NOT_SYNCED on genesis, well-known, and catalog
    for path in [
        "/v1/genesis",
        "/.well-known/digitalterrakey.json",
        "/v1/catalog/v1",
    ] {
        let resp = app
            .clone()
            .oneshot(Request::get(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(
            resp.status(),
            StatusCode::SERVICE_UNAVAILABLE,
            "expected 503 on pre-sync {path}"
        );
        let json = body_json(resp).await;
        assert_eq!(json["error_code"], "RELAY_NOT_SYNCED");
    }

    // 2. Read-only GET routes remain operational (200)
    for get_path in ["/v1/health", "/v1/buoys", "/v1/openapi.json"] {
        let resp = app
            .clone()
            .oneshot(Request::get(get_path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK, "expected 200 on {get_path}");
    }

    // 3. All mutation, signing, key-derivation, forge, and ingest endpoints return 403 RELAY_READ_ONLY
    for (method, path, body) in [
        (
            "POST",
            "/v1/keys/derive",
            r#"{"lat":20.6597,"lon":-103.3496,"zoom":20.0,"format":"raw_seed"}"#,
        ),
        (
            "POST",
            "/v1/probe/scan",
            r#"{"lat":20.6597,"lon":-103.3496,"zoom":20.0,"radius_m":500,"discovered_places":[]}"#,
        ),
        ("POST", "/v1/forge/session", ""),
        ("POST", "/v1/forge/00000000-0000-0000-0000-000000000000/pick", "{}"),
        (
            "POST",
            "/v1/forge/00000000-0000-0000-0000-000000000000/finalize",
            "{}",
        ),
        ("POST", "/v1/ingest/facecheck/pulse", "{}"),
        ("POST", "/v1/accounts/events", "{}"),
        ("POST", "/v1/lighthouses/LH-MXZLO/dock", "{}"),
        ("POST", "/v1/threat/honeypot", "{}"),
        ("POST", "/v1/threat/kraken/simulate", "{}"),
        ("POST", "/v1/data/api-keys", "{}"),
    ] {
        let req = Request::builder()
            .method(method)
            .uri(path)
            .header("content-type", "application/json")
            .header("x-api-key", "test-api-key")
            .body(Body::from(body))
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(
            resp.status(),
            StatusCode::FORBIDDEN,
            "expected 403 RELAY_READ_ONLY on {method} {path}"
        );
        let json = body_json(resp).await;
        assert_eq!(json["error_code"], "RELAY_READ_ONLY");
        assert_eq!(json["message"], "relay nodes are read-only verifying mirrors");
    }

    // 4. POST /mcp allows discovery & read-only RPCs (gated by -32053 pre-sync) while blocking mutations (-32003)
    let mcp_init = app
        .clone()
        .oneshot(
            Request::post("/mcp")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26"}}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(mcp_init.status(), StatusCode::OK);
    assert_eq!(
        body_json(mcp_init).await["result"]["protocolVersion"],
        "2025-03-26"
    );

    let mcp_unsynced_read = app
        .clone()
        .oneshot(
            Request::post("/mcp")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"dtk_get_earth_key_pulse","arguments":{}}}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(mcp_unsynced_read.status(), StatusCode::OK);
    assert_eq!(body_json(mcp_unsynced_read).await["error"]["code"], -32053);

    let mcp_write_blocked = app
        .clone()
        .oneshot(
            Request::post("/mcp")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"dtk_push_pulse","arguments":{"basin_id":"river:public-global","payload":"blocked"}}}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(mcp_write_blocked.status(), StatusCode::OK);
    assert_eq!(body_json(mcp_write_blocked).await["error"]["code"], -32003);

    // 5. GET /mcp SSE fails closed with 503 RELAY_NOT_SYNCED before initial upstream sync
    let mcp_sse_unsynced = app
        .oneshot(Request::get("/mcp").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(mcp_sse_unsynced.status(), StatusCode::SERVICE_UNAVAILABLE);
}

#[tokio::test]
async fn get_catalog_v1_serves_cached_manifest_from_ram_without_locking_sqlite_or_drifting() {
    use digitalterrakey_server::catalog::verify_signed_catalog;

    let state = AppState::new(AppConfig::in_memory_for_test()).unwrap();
    let app = build_router(state.clone());
    let pub_key_hex = state.signer.public_key_hex();

    // Hold SQLite catalog mutex to prove GET /v1/catalog/v1 serves directly from RAM
    let _catalog_guard = state.catalog.lock().await;

    let r1 = tokio::time::timeout(
        std::time::Duration::from_secs(1),
        app.clone()
            .oneshot(Request::get("/v1/catalog/v1").body(Body::empty()).unwrap()),
    )
    .await
    .expect("GET /v1/catalog/v1 must not block on SQLite catalog mutex")
    .unwrap();
    assert_eq!(r1.status(), StatusCode::OK);
    let m1: SignedCatalogManifest = serde_json::from_value(body_json(r1).await).unwrap();

    let r2 = tokio::time::timeout(
        std::time::Duration::from_secs(1),
        app.clone()
            .oneshot(Request::get("/v1/catalog/v1").body(Body::empty()).unwrap()),
    )
    .await
    .expect("second GET /v1/catalog/v1 must not block on SQLite catalog mutex")
    .unwrap();
    assert_eq!(r2.status(), StatusCode::OK);
    let m2: SignedCatalogManifest = serde_json::from_value(body_json(r2).await).unwrap();

    assert_eq!(m1.catalog_cid_blake3, m2.catalog_cid_blake3);
    assert_eq!(m1.signature_hex, m2.signature_hex);
    assert_eq!(m1.payload, m2.payload);
    verify_signed_catalog(&m1, &pub_key_hex).unwrap();

    // Releasing SQLite lock, mutating catalog, and calling refresh_cached_catalog updates RAM cache
    drop(_catalog_guard);
    state
        .catalog
        .lock()
        .await
        .upsert_buoy_origin(&BuoyOrigin {
            buoy_id: "NDBC-46059".into(),
            name: "California Offshore".into(),
            source_kind: BuoySourceKind::NoaaNdbc,
            lat: 38.05,
            lon: -129.97,
        })
        .unwrap();
    let refreshed = state.refresh_cached_catalog().await.unwrap();
    assert_eq!(refreshed.payload.buoys.len(), m1.payload.buoys.len() + 1);

    let r3 = app
        .oneshot(Request::get("/v1/catalog/v1").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(r3.status(), StatusCode::OK);
    let m3: SignedCatalogManifest = serde_json::from_value(body_json(r3).await).unwrap();
    assert_eq!(m3, refreshed);
    verify_signed_catalog(&m3, &pub_key_hex).unwrap();
}

#[tokio::test]
async fn mcp_endpoint_enforces_64kib_limit_rate_limit_mmdb_and_stateless_basin_lifecycle() {
    use axum::extract::ConnectInfo;
    use digitalterrakey_crypto::{verify_bio_receipt, verify_stateless_token, BasinMerkleTree};
    use digitalterrakey_server::mmdb::build_test_city_mmdb;
    use digitalterrakey_server::routes::public::HealthMetricsResponse;
    use digitalterrakey_server::ticker::process_priority_item;
    use std::net::SocketAddr;

    let mut cfg = AppConfig::in_memory_for_test();
    cfg.trusted_proxies = vec!["10.0.0.1".parse().unwrap()];
    let tmp_mmdb = std::env::temp_dir().join(format!("dtk-test-mcp-{}.mmdb", uuid::Uuid::new_v4()));
    let mmdb_bytes = build_test_city_mmdb(&[(
        "203.0.113.0/24",
        "Guadalajara",
        "MX",
        20.6667,
        -103.3333,
    )]);
    std::fs::write(&tmp_mmdb, &mmdb_bytes).unwrap();
    cfg.mmdb_path = Some(tmp_mmdb.to_string_lossy().into_owned());

    let state = AppState::new(cfg).unwrap();
    let _ = std::fs::remove_file(&tmp_mmdb);
    let base_sec = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let _ = run_single_tick(&state, base_sec).await;
    let app = build_router(state.clone());

    // 1. POST /mcp > 64 KiB returns HTTP 413 Payload Too Large
    let oversized_payload = "x".repeat(65 * 1024);
    let oversized_body = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": {
            "name": "dtk_push_pulse",
            "arguments": { "basin_id": "river:public-global", "payload": oversized_payload }
        }
    })
    .to_string();
    assert!(oversized_body.len() > 64 * 1024);
    let oversized_resp = app
        .clone()
        .oneshot(
            Request::post("/mcp")
                .header("content-type", "application/json")
                .body(Body::from(oversized_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(oversized_resp.status(), StatusCode::PAYLOAD_TOO_LARGE);

    // 1b. Far-future occurred_at_ms (i64::MAX) is rejected with -32602 Invalid params without enqueueing
    let far_future_resp = app
        .clone()
        .oneshot(
            Request::post("/mcp")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "jsonrpc": "2.0",
                        "id": 2,
                        "method": "tools/call",
                        "params": {
                            "name": "dtk_push_pulse",
                            "arguments": {
                                "basin_id": "river:public-global",
                                "payload": "far-future-attempt",
                                "occurred_at_ms": i64::MAX
                            }
                        }
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(far_future_resp.status(), StatusCode::OK);
    assert_eq!(body_json(far_future_resp).await["error"]["code"], -32602);

    // 2. Public pulse to river:public-global attaches coarse MMDB geo (defeating spoofed left XFF prefix & IPv4-mapped proxy), rate-limits after 10, and collapses to 1 leaf
    let proxy_addr: SocketAddr = "[::ffff:10.0.0.1]:44321".parse().unwrap();
    for i in 0..10_u32 {
        let mut req = Request::post("/mcp")
            .header("content-type", "application/json")
            .header("x-forwarded-for", "198.51.100.250, 203.0.113.42, 10.0.0.1")
            .body(Body::from(
                serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": 100 + i,
                    "method": "tools/call",
                    "params": {
                        "name": "dtk_push_pulse",
                        "arguments": {
                            "basin_id": "river:public-global",
                            "payload": format!("public-entropy-{i}"),
                            "occurred_at_ms": base_sec * 1000 + i64::from(i)
                        }
                    }
                })
                .to_string(),
            ))
            .unwrap();
        req.extensions_mut().insert(ConnectInfo(proxy_addr));
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let body = body_json(resp).await;
        let sc = &body["result"]["structuredContent"];
        assert_eq!(sc["accepted"], true);
        assert_eq!(sc["queue_lane"], "public_mcp");
        assert_eq!(sc["coarse_geo"]["approx_city"], "Guadalajara");
        assert_eq!(sc["coarse_geo"]["approx_country"], "MX");
        assert!((sc["coarse_geo"]["approx_lat"].as_f64().unwrap() - 20.7).abs() < 1e-6);
        assert!((sc["coarse_geo"]["approx_lon"].as_f64().unwrap() - (-103.3)).abs() < 1e-6);
    }

    // 11th burst request from same IP window (even presented as canonical IPv4 proxy & ::ffff:203.0.113.42) is rate-limited (-32029)
    let mut limited_req = Request::post("/mcp")
        .header("content-type", "application/json")
        .header("x-forwarded-for", "::ffff:203.0.113.42, 10.0.0.1")
        .body(Body::from(
            serde_json::json!({
                "jsonrpc": "2.0",
                "id": 111,
                "method": "tools/call",
                "params": {
                    "name": "dtk_push_pulse",
                    "arguments": { "basin_id": "river:public-global", "payload": "burst-11" }
                }
            })
            .to_string(),
        ))
        .unwrap();
    limited_req.extensions_mut().insert(ConnectInfo("10.0.0.1:44322".parse::<SocketAddr>().unwrap()));
    let limited_resp = app.clone().oneshot(limited_req).await.unwrap();
    assert_eq!(limited_resp.status(), StatusCode::OK);
    assert_eq!(body_json(limited_resp).await["error"]["code"], -32029);

    // Drain public_mcp_rx and verify 10 pushes collapse into 1 leaf in basins_merkle_root
    if let Some(mut pub_rx) = state.public_mcp_rx.lock().await.take() {
        while let Ok(item) = pub_rx.try_recv() {
            process_priority_item(&state, item).await;
        }
    }
    let _ = run_single_tick(&state, base_sec + 1).await;
    let snap_after_pub: StreamDeltaEnvelope = serde_json::from_value(
        body_json(
            app.clone()
                .oneshot(Request::get("/v1/stream/snapshot").body(Body::empty()).unwrap())
                .await
                .unwrap(),
        )
        .await,
    )
    .unwrap();
    assert_eq!(snap_after_pub.delta.active_basins_count, 1);
    assert_eq!(snap_after_pub.delta.active_basins.len(), 1);
    assert_eq!(
        snap_after_pub.delta.active_basins[0].basin_id,
        "river:public-global"
    );
    let expected_root = hex::encode(
        BasinMerkleTree::from_basin_states(&snap_after_pub.delta.active_basins).root(),
    );
    assert_eq!(snap_after_pub.delta.basins_merkle_root, expected_root);

    // 3. dtk_register_basin requires auth, quantizes coords, issues dtk_stream_*, updates /v1/catalog/v1, routes to verified_tx, and supports revocation
    let unauth_reg = app
        .clone()
        .oneshot(
            Request::post("/mcp")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "jsonrpc": "2.0",
                        "id": 200,
                        "method": "tools/call",
                        "params": {
                            "name": "dtk_register_basin",
                            "arguments": {
                                "basin_id": "lake:chapala-mcp",
                                "display_name": "Lake Chapala MCP",
                                "kind": "lake",
                                "expected_hz": 2.0
                            }
                        }
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(body_json(unauth_reg).await["error"]["code"], -32001);

    let reg_resp = app
        .clone()
        .oneshot(
            Request::post("/mcp")
                .header("content-type", "application/json")
                .header("x-api-key", "test-api-key")
                .body(Body::from(
                    serde_json::json!({
                        "jsonrpc": "2.0",
                        "id": 201,
                        "method": "tools/call",
                        "params": {
                            "name": "dtk_register_basin",
                            "arguments": {
                                "basin_id": "lake:chapala-mcp",
                                "display_name": "Lake Chapala MCP",
                                "kind": "lake",
                                "expected_hz": 2.0,
                                "approx_country": "MX",
                                "approx_lat": 20.2812,
                                "approx_lon": -103.0411
                            }
                        }
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(reg_resp.status(), StatusCode::OK);
    let reg_json = body_json(reg_resp).await;
    let reg_result: BasinRegistrationResult =
        serde_json::from_value(reg_json["result"]["structuredContent"].clone()).unwrap();
    assert!((reg_result.basin.approx_lat.unwrap() - 20.3).abs() < 1e-9);
    assert!((reg_result.basin.approx_lon.unwrap() - (-103.0)).abs() < 1e-9);
    assert!(reg_result.stream_token.starts_with(DTK_STREAM_TOKEN_PREFIX));
    let (tok_prefix, tok_claims) = verify_stateless_token(
        &reg_result.stream_token,
        &state.signer.public_key_hex(),
        base_sec + 2,
    )
    .unwrap();
    assert_eq!(tok_prefix, DTK_STREAM_TOKEN_PREFIX);
    assert_eq!(tok_claims.basin_id.as_deref(), Some("lake:chapala-mcp"));

    let cat_resp = app
        .clone()
        .oneshot(Request::get("/v1/catalog/v1").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let catalog: SignedCatalogManifest = serde_json::from_value(body_json(cat_resp).await).unwrap();
    let catalog_chapala = catalog
        .payload
        .basins
        .iter()
        .find(|b| b.basin_id == "lake:chapala-mcp")
        .expect("registered basin in cached catalog");
    assert!((catalog_chapala.approx_lat.unwrap() - 20.3).abs() < 1e-9);
    assert!((catalog_chapala.approx_lon.unwrap() - (-103.0)).abs() < 1e-9);

    let auth_push = app
        .clone()
        .oneshot(
            Request::post("/mcp")
                .header("content-type", "application/json")
                .header("authorization", format!("Bearer {}", reg_result.stream_token))
                .body(Body::from(
                    serde_json::json!({
                        "jsonrpc": "2.0",
                        "id": 202,
                        "method": "tools/call",
                        "params": {
                            "name": "dtk_push_pulse",
                            "arguments": {
                                "basin_id": "lake:chapala-mcp",
                                "payload": "lake-sample-1",
                                "occurred_at_ms": (base_sec + 2) * 1000
                            }
                        }
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(
        body_json(auth_push).await["result"]["structuredContent"]["queue_lane"],
        "verified"
    );

    assert!(state.revoke_access_key(&reg_result.key_id).await.unwrap());
    let revoked_push = app
        .clone()
        .oneshot(
            Request::post("/mcp")
                .header("content-type", "application/json")
                .header("authorization", format!("Bearer {}", reg_result.stream_token))
                .body(Body::from(
                    serde_json::json!({
                        "jsonrpc": "2.0",
                        "id": 203,
                        "method": "tools/call",
                        "params": {
                            "name": "dtk_push_pulse",
                            "arguments": {
                                "basin_id": "lake:chapala-mcp",
                                "payload": "lake-sample-revoked"
                            }
                        }
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(body_json(revoked_push).await["error"]["code"], -32001);

    // 4. dtk_push_facecheck_pulse accepts birth + pulse_end, returns Ed25519-signed receipt, updates ACTIVE -> FLATLINE
    let now_fc = base_sec;
    let fish_id = "e".repeat(64);

    let birth_args = serde_json::json!({
        "fish_id": fish_id,
        "event_kind": "birth",
        "identity_tier": "kyc_id_verified",
        "is_master": false,
        "event_hash": "mcp-fc-birth-1",
        "coarse_region": { "lat": 20.66, "lon": -103.35, "precision_km": 15.0 },
        "occurred_at_ms": now_fc * 1000
    });
    let birth_sig = sign_facecheck("test-fc-secret", now_fc, &serde_json::to_string(&birth_args).unwrap());
    let birth_resp = app
        .clone()
        .oneshot(
            Request::post("/mcp")
                .header("content-type", "application/json")
                .header("x-facecheck-key-id", "fc-test")
                .header("x-facecheck-timestamp", now_fc.to_string())
                .header("x-facecheck-signature", birth_sig)
                .body(Body::from(
                    serde_json::json!({
                        "jsonrpc": "2.0",
                        "id": 300,
                        "method": "tools/call",
                        "params": { "name": "dtk_push_facecheck_pulse", "arguments": birth_args }
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(birth_resp.status(), StatusCode::OK);
    let birth_receipt: SignedBioSnapshotReceipt = serde_json::from_value(
        body_json(birth_resp).await["result"]["structuredContent"].clone(),
    )
    .unwrap();
    verify_bio_receipt(&birth_receipt, &state.signer.public_key_hex()).unwrap();
    assert_eq!(birth_receipt.receipt.event_kind, FaceCheckEventKind::Birth);

    let mut verified_rx = state.verified_rx.lock().await.take().unwrap();
    while let Ok(item) = verified_rx.try_recv() {
        process_priority_item(&state, item).await;
    }
    let _ = run_single_tick(&state, base_sec + 2).await;

    let school_active_resp = app
        .clone()
        .oneshot(
            Request::post("/mcp")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "jsonrpc": "2.0",
                        "id": 301,
                        "method": "resources/read",
                        "params": { "uri": "dtk://school/active" }
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let school_active_text = body_json(school_active_resp).await["result"]["contents"][0]["text"]
        .as_str()
        .unwrap()
        .to_string();
    let school_active_val: Value = serde_json::from_str(&school_active_text).unwrap();
    assert_eq!(school_active_val["active_school_delta"][0]["pulse_state"], "active");
    assert_eq!(school_active_val["active_school_delta"][0]["ecg_amplitude"], 1.0);

    let end_args = serde_json::json!({
        "fish_id": fish_id,
        "event_kind": "pulse_end",
        "identity_tier": "kyc_id_verified",
        "event_hash": "mcp-fc-end-1",
        "occurred_at_ms": (now_fc + 1) * 1000
    });
    let end_sig = sign_facecheck("test-fc-secret", now_fc, &serde_json::to_string(&end_args).unwrap());
    let end_resp = app
        .clone()
        .oneshot(
            Request::post("/mcp")
                .header("content-type", "application/json")
                .header("x-facecheck-key-id", "fc-test")
                .header("x-facecheck-timestamp", now_fc.to_string())
                .header("x-facecheck-signature", end_sig)
                .body(Body::from(
                    serde_json::json!({
                        "jsonrpc": "2.0",
                        "id": 302,
                        "method": "tools/call",
                        "params": { "name": "dtk_push_facecheck_pulse", "arguments": end_args }
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(end_resp.status(), StatusCode::OK);
    let end_receipt: SignedBioSnapshotReceipt = serde_json::from_value(
        body_json(end_resp).await["result"]["structuredContent"].clone(),
    )
    .unwrap();
    verify_bio_receipt(&end_receipt, &state.signer.public_key_hex()).unwrap();
    assert_eq!(end_receipt.receipt.event_kind, FaceCheckEventKind::PulseEnd);

    while let Ok(item) = verified_rx.try_recv() {
        process_priority_item(&state, item).await;
    }
    let _ = run_single_tick(&state, base_sec + 3).await;

    let school_flat_resp = app
        .clone()
        .oneshot(
            Request::post("/mcp")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "jsonrpc": "2.0",
                        "id": 303,
                        "method": "resources/read",
                        "params": { "uri": "dtk://school/active" }
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let school_flat_text = body_json(school_flat_resp).await["result"]["contents"][0]["text"]
        .as_str()
        .unwrap()
        .to_string();
    let school_flat_val: Value = serde_json::from_str(&school_flat_text).unwrap();
    assert_eq!(school_flat_val["active_school_delta"][0]["pulse_state"], "flatline");
    assert_eq!(school_flat_val["active_school_delta"][0]["ecg_amplitude"], 0.0);

    let snap_flat: StreamDeltaEnvelope = serde_json::from_value(
        body_json(
            app.clone()
                .oneshot(Request::get("/v1/stream/snapshot").body(Body::empty()).unwrap())
                .await
                .unwrap(),
        )
        .await,
    )
    .unwrap();
    assert_eq!(
        snap_flat.delta.active_school_delta[0].pulse_state,
        FishPulseState::Flatline
    );
    assert_eq!(snap_flat.delta.active_school_delta[0].ecg_amplitude, 0.0);

    // 5. GET /v1/health/metrics reports live drops, depths, and node mode
    let metrics_resp = app
        .oneshot(Request::get("/v1/health/metrics").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(metrics_resp.status(), StatusCode::OK);
    let metrics: HealthMetricsResponse =
        serde_json::from_value(body_json(metrics_resp).await).unwrap();
    assert_eq!(metrics.existence_seq, 3);
    assert_eq!(metrics.rate_limited_drops, 1);
    assert_eq!(metrics.node_mode, "primary");
    assert_eq!(metrics.active_basins, 2);
}

#[tokio::test]
async fn health_metrics_and_explicit_cors_enforce_policy() {
    // Default policy allows https://digitalterrakey.com and rejects unknown origin
    let default_state = AppState::new(AppConfig::in_memory_for_test()).unwrap();
    let default_app = build_router(default_state);

    let allowed = default_app
        .clone()
        .oneshot(
            Request::get("/v1/health/metrics")
                .header("origin", "https://digitalterrakey.com")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(allowed.status(), StatusCode::OK);
    assert_eq!(
        allowed
            .headers()
            .get("access-control-allow-origin")
            .and_then(|v| v.to_str().ok()),
        Some("https://digitalterrakey.com")
    );

    let blocked = default_app
        .oneshot(
            Request::get("/v1/health/metrics")
                .header("origin", "https://evil.example")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(blocked.status(), StatusCode::OK);
    assert!(
        blocked.headers().get("access-control-allow-origin").is_none(),
        "unknown origin must not receive access-control-allow-origin under default policy"
    );

    // Wildcard "*" permits any origin
    let mut wild_cfg = AppConfig::in_memory_for_test();
    wild_cfg.cors_origins = vec!["*".into()];
    let wild_app = build_router(AppState::new(wild_cfg).unwrap());
    let wild_resp = wild_app
        .oneshot(
            Request::get("/v1/health/metrics")
                .header("origin", "https://custom-app.example")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(
        wild_resp
            .headers()
            .get("access-control-allow-origin")
            .and_then(|v| v.to_str().ok()),
        Some("*")
    );

    // Explicit configured origin list allows only configured origin
    let mut custom_cfg = AppConfig::in_memory_for_test();
    custom_cfg.cors_origins = vec!["https://app.example.org".into()];
    let custom_app = build_router(AppState::new(custom_cfg).unwrap());
    let custom_ok = custom_app
        .clone()
        .oneshot(
            Request::get("/v1/health/metrics")
                .header("origin", "https://app.example.org")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(
        custom_ok
            .headers()
            .get("access-control-allow-origin")
            .and_then(|v| v.to_str().ok()),
        Some("https://app.example.org")
    );
    let custom_denied = custom_app
        .oneshot(
            Request::get("/v1/health/metrics")
                .header("origin", "https://digitalterrakey.com")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(custom_denied
        .headers()
        .get("access-control-allow-origin")
        .is_none());
}

struct SseFrameReader {
    resp: reqwest::Response,
    buf: Vec<u8>,
}

impl SseFrameReader {
    fn new(resp: reqwest::Response) -> Self {
        Self {
            resp,
            buf: Vec::new(),
        }
    }

    fn take_complete_frame(&mut self) -> Option<(String, String)> {
        loop {
            let split = self
                .buf
                .windows(2)
                .position(|w| w == b"\n\n")
                .map(|p| (p, 2))
                .or_else(|| {
                    self.buf
                        .windows(4)
                        .position(|w| w == b"\r\n\r\n")
                        .map(|p| (p, 4))
                });
            let (end_pos, sep_len) = split?;
            let raw = self.buf.drain(..end_pos + sep_len).collect::<Vec<u8>>();
            let block = String::from_utf8_lossy(&raw[..end_pos]);

            let mut event_name = String::new();
            let mut data_lines = Vec::new();
            for line in block.lines() {
                let line = line.trim_end_matches('\r');
                if line.is_empty() || line.starts_with(':') {
                    continue;
                }
                if let Some(rest) = line.strip_prefix("event:") {
                    event_name = rest.trim().to_string();
                } else if let Some(rest) = line.strip_prefix("data:") {
                    data_lines.push(rest.strip_prefix(' ').unwrap_or(rest).to_string());
                }
            }
            if !data_lines.is_empty() {
                return Some((event_name, data_lines.join("\n")));
            }
        }
    }

    async fn next_frame(&mut self) -> (String, String) {
        loop {
            if let Some(frame) = self.take_complete_frame() {
                return frame;
            }
            let chunk = self
                .resp
                .chunk()
                .await
                .expect("SSE chunk read")
                .expect("SSE stream ended unexpectedly");
            self.buf.extend_from_slice(&chunk);
        }
    }

    async fn next_tick_delta_matching<F>(&mut self, mut predicate: F) -> StreamDeltaEnvelope
    where
        F: FnMut(&StreamDeltaEnvelope) -> bool,
    {
        loop {
            let (event, data) = self.next_frame().await;
            assert_eq!(event, "tick_delta", "expected tick_delta event, got {event}");
            let env: StreamDeltaEnvelope = serde_json::from_str(&data).unwrap();
            if predicate(&env) {
                return env;
            }
        }
    }
}

#[tokio::test]
async fn live_tcp_mcp_sse_emits_catalog_sync_and_1hz_tick_delta_and_anti_bias() {
    use digitalterrakey_crypto::BasinMerkleTree;
    use digitalterrakey_mcp::McpCatalogAndLiveState;
    use digitalterrakey_server::catalog::verify_signed_catalog;
    use digitalterrakey_server::relay::spawn_relay_loop;
    use digitalterrakey_server::ticker::spawn_priority_tick_loop;
    use std::net::SocketAddr;
    use std::time::{SystemTime, UNIX_EPOCH};

    let now_sec = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;

    // 1. Start live Primary with 1 Hz priority tick loop on ephemeral TCP port
    let mut primary_cfg = AppConfig::from_lookup(|k| match k {
        "DIGITALTERRAKEY_WORLD_ID" => Some("DTK-W01".into()),
        "DIGITALTERRAKEY_GENESIS_UNIX_SEC" => Some((now_sec - 10).to_string()),
        "DIGITALTERRAKEY_BEACON_SEED_HEX" => Some("6b".repeat(32)),
        "DIGITALTERRAKEY_CATALOG_PATH" => Some(":memory:".into()),
        "DIGITALTERRAKEY_DB_PATH" => Some(":memory:".into()),
        "DIGITALTERRAKEY_ENABLE_LIVE_INGESTORS" => Some("false".into()),
        "DIGITALTERRAKEY_FACECHECK_SECRETS" => Some("fc-test:test-fc-secret".into()),
        _ => None,
    })
    .unwrap();
    primary_cfg.api_key_sha256_hashes.insert(sha256_hex("test-api-key"));
    let primary_state = AppState::new(primary_cfg).unwrap();
    let primary_pubkey = primary_state.signer.public_key_hex();

    let physical_rx = primary_state.ingest_rx.lock().await.take().unwrap();
    let verified_rx = primary_state.verified_rx.lock().await.take().unwrap();
    let public_mcp_rx = primary_state.public_mcp_rx.lock().await.take().unwrap();
    let tick_loop = spawn_priority_tick_loop(
        primary_state.clone(),
        physical_rx,
        verified_rx,
        public_mcp_rx,
    );

    let primary_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let primary_addr = primary_listener.local_addr().unwrap();
    let primary_base = format!("http://{primary_addr}");
    let primary_srv = tokio::spawn({
        let state = primary_state.clone();
        async move {
            let _ = axum::serve(
                primary_listener,
                build_router(state).into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await;
        }
    });

    // 2. Start live Verifying Relay connected to Primary
    let relay_cfg = AppConfig::from_lookup(|k| match k {
        "DIGITALTERRAKEY_NODE_MODE" => Some("relay".into()),
        "DIGITALTERRAKEY_UPSTREAM_URL" => Some(primary_base.clone()),
        "DIGITALTERRAKEY_EXPECTED_BEACON_PUBKEY_HEX" => Some(primary_pubkey.clone()),
        "DIGITALTERRAKEY_ENABLE_LIVE_INGESTORS" => Some("false".into()),
        "DIGITALTERRAKEY_CATALOG_PATH" => Some(":memory:".into()),
        "DIGITALTERRAKEY_DB_PATH" => Some(":memory:".into()),
        _ => None,
    })
    .unwrap();
    let relay_state = AppState::new(relay_cfg).unwrap();
    let relay_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let relay_addr = relay_listener.local_addr().unwrap();
    let relay_base = format!("http://{relay_addr}");
    let relay_srv = tokio::spawn({
        let state = relay_state.clone();
        async move {
            let _ = axum::serve(
                relay_listener,
                build_router(state).into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await;
        }
    });
    let relay_loop = spawn_relay_loop(relay_state.clone(), primary_base.clone());

    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            if relay_state.upstream_catalog.read().await.is_some()
                && relay_state.ring.read().await.latest_envelope().is_some()
            {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("relay synced catalog and initial envelope from primary");

    // 3. Connect GET /mcp SSE streams to BOTH Primary and Relay, verify initial catalog_sync frames
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .unwrap();

    let primary_sse_resp = http
        .get(format!("{primary_base}/mcp"))
        .header("accept", "text/event-stream")
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();
    assert!(primary_sse_resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .starts_with("text/event-stream"));

    let relay_sse_resp = http
        .get(format!("{relay_base}/mcp"))
        .header("accept", "text/event-stream")
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();
    assert!(relay_sse_resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .starts_with("text/event-stream"));

    let mut primary_sse = SseFrameReader::new(primary_sse_resp);
    let mut relay_sse = SseFrameReader::new(relay_sse_resp);

    let (p_ev, p_data) = tokio::time::timeout(Duration::from_secs(3), primary_sse.next_frame())
        .await
        .expect("primary catalog_sync frame");
    assert_eq!(p_ev, "catalog_sync");
    let primary_sync: McpCatalogAndLiveState = serde_json::from_str(&p_data).unwrap();
    verify_signed_catalog(&primary_sync.catalog, &primary_pubkey).unwrap();

    let (r_ev, r_data) = tokio::time::timeout(Duration::from_secs(3), relay_sse.next_frame())
        .await
        .expect("relay catalog_sync frame");
    assert_eq!(r_ev, "catalog_sync");
    let relay_sync: McpCatalogAndLiveState = serde_json::from_str(&r_data).unwrap();
    verify_signed_catalog(&relay_sync.catalog, &primary_pubkey).unwrap();
    assert_eq!(
        relay_sync.catalog.catalog_cid_blake3,
        primary_sync.catalog.catalog_cid_blake3
    );

    // 4. Verify Relay blocks POST /mcp dtk_push_pulse with -32003 (RELAY_READ_ONLY)
    let relay_blocked: Value = http
        .post(format!("{relay_base}/mcp"))
        .json(&serde_json::json!({
            "jsonrpc": "2.0",
            "id": 900,
            "method": "tools/call",
            "params": {
                "name": "dtk_push_pulse",
                "arguments": {
                    "basin_id": "river:public-global",
                    "payload": "blocked-on-relay"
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
    assert_eq!(relay_blocked["error"]["code"], -32003);

    // 5. Send rapid burst of 5 dtk_push_pulse calls into river:public-global + FaceCheck birth via POST /mcp
    for i in 0..5_u32 {
        let resp: Value = http
            .post(format!("{primary_base}/mcp"))
            .json(&serde_json::json!({
                "jsonrpc": "2.0",
                "id": 1000 + i,
                "method": "tools/call",
                "params": {
                    "name": "dtk_push_pulse",
                    "arguments": {
                        "basin_id": "river:public-global",
                        "payload": format!("anti-bias-burst-{i}")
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
        assert_eq!(resp["result"]["structuredContent"]["accepted"], true);
    }

    let now_fc = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let fish_id = "d".repeat(64);
    let birth_args = serde_json::json!({
        "fish_id": fish_id,
        "event_kind": "birth",
        "identity_tier": "kyc_id_verified",
        "is_master": true,
        "event_hash": "sse-fc-birth-1",
        "coarse_region": { "lat": 20.66, "lon": -103.35, "precision_km": 15.0 },
        "occurred_at_ms": now_fc * 1000
    });
    let birth_sig = sign_facecheck(
        "test-fc-secret",
        now_fc,
        &serde_json::to_string(&birth_args).unwrap(),
    );
    let birth_resp: Value = http
        .post(format!("{primary_base}/mcp"))
        .header("x-facecheck-key-id", "fc-test")
        .header("x-facecheck-timestamp", now_fc.to_string())
        .header("x-facecheck-signature", birth_sig)
        .json(&serde_json::json!({
            "jsonrpc": "2.0",
            "id": 2000,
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

    // 6. Verify 1 Hz tick_delta SSE frames on BOTH Primary and Relay show collapsed basin + Active fish
    let is_active_birth = |env: &StreamDeltaEnvelope| {
        env.delta.active_basins.len() == 1
            && !env.delta.active_school_delta.is_empty()
            && env.delta.active_school_delta[0].pulse_state == FishPulseState::Active
    };

    let primary_active = tokio::time::timeout(
        Duration::from_secs(6),
        primary_sse.next_tick_delta_matching(is_active_birth),
    )
    .await
    .expect("primary tick_delta with collapsed basin and active fish");

    let relay_active = tokio::time::timeout(
        Duration::from_secs(6),
        relay_sse.next_tick_delta_matching(is_active_birth),
    )
    .await
    .expect("relay tick_delta with collapsed basin and active fish");

    for (label, env) in [("primary", &primary_active), ("relay", &relay_active)] {
        assert_eq!(env.stream_schema, DTK_STREAM_SCHEMA_VERSION, "{label} schema");
        assert_eq!(env.delta.active_basins.len(), 1, "{label} anti-bias collapse");
        assert_eq!(env.delta.active_basins[0].basin_id, "river:public-global");
        let expected_root = hex::encode(
            BasinMerkleTree::from_basin_states(&env.delta.active_basins).root(),
        );
        assert_eq!(env.delta.basins_merkle_root, expected_root, "{label} merkle root");
        assert_eq!(env.delta.active_school_delta.len(), 1);
        assert!(env.delta.active_school_delta[0].birth_existence_seq > 0);
        assert_eq!(env.delta.active_school_delta[0].ecg_amplitude, 1.0);
        verify_public_pulse(&env.pulse, &primary_pubkey).unwrap();
    }
    let primary_birth_seq = primary_active.delta.active_school_delta[0].birth_existence_seq;
    let relay_birth_seq = relay_active.delta.active_school_delta[0].birth_existence_seq;
    assert_eq!(
        primary_active.pulse.pulse_hash, relay_active.pulse.pulse_hash,
        "relay active tick_delta must match primary pulse_hash"
    );

    // 7. Send FaceCheck pulse_end and verify 1 Hz tick_delta transitions to Flatline (0.0) on Primary & Relay
    let end_args = serde_json::json!({
        "fish_id": fish_id,
        "event_kind": "pulse_end",
        "identity_tier": "kyc_id_verified",
        "event_hash": "sse-fc-end-1",
        "occurred_at_ms": (now_fc + 1) * 1000
    });
    let end_sig = sign_facecheck(
        "test-fc-secret",
        now_fc,
        &serde_json::to_string(&end_args).unwrap(),
    );
    let end_resp: Value = http
        .post(format!("{primary_base}/mcp"))
        .header("x-facecheck-key-id", "fc-test")
        .header("x-facecheck-timestamp", now_fc.to_string())
        .header("x-facecheck-signature", end_sig)
        .json(&serde_json::json!({
            "jsonrpc": "2.0",
            "id": 2001,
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

    let is_flatline = |env: &StreamDeltaEnvelope| {
        !env.delta.active_school_delta.is_empty()
            && env.delta.active_school_delta[0].pulse_state == FishPulseState::Flatline
    };

    let primary_flat = tokio::time::timeout(
        Duration::from_secs(6),
        primary_sse.next_tick_delta_matching(is_flatline),
    )
    .await
    .expect("primary tick_delta with Flatline fish");

    let relay_flat = tokio::time::timeout(
        Duration::from_secs(6),
        relay_sse.next_tick_delta_matching(is_flatline),
    )
    .await
    .expect("relay tick_delta with Flatline fish");

    for (label, env, expected_birth_seq) in [
        ("primary", &primary_flat, primary_birth_seq),
        ("relay", &relay_flat, relay_birth_seq),
    ] {
        assert_eq!(env.stream_schema, DTK_STREAM_SCHEMA_VERSION, "{label} schema");
        assert_eq!(env.delta.active_basins.len(), 1);
        assert_eq!(env.delta.active_basins[0].basin_id, "river:public-global");
        let expected_root = hex::encode(
            BasinMerkleTree::from_basin_states(&env.delta.active_basins).root(),
        );
        assert_eq!(env.delta.basins_merkle_root, expected_root);
        assert_eq!(env.delta.active_school_delta.len(), 1);
        assert_eq!(
            env.delta.active_school_delta[0].birth_existence_seq,
            expected_birth_seq
        );
        assert_eq!(
            env.delta.active_school_delta[0].pulse_state,
            FishPulseState::Flatline
        );
        assert_eq!(env.delta.active_school_delta[0].ecg_amplitude, 0.0);
        verify_public_pulse(&env.pulse, &primary_pubkey).unwrap();
    }
    assert_eq!(
        primary_flat.pulse.pulse_hash, relay_flat.pulse.pulse_hash,
        "relay flatline tick_delta must match primary pulse_hash"
    );

    relay_loop.abort();
    relay_srv.abort();
    tick_loop.abort();
    primary_srv.abort();
}

#[tokio::test]
async fn server_exposes_official_brand_svg_routes() {
    let state = AppState::new(AppConfig::in_memory_for_test()).unwrap();
    let app = build_router(state);
    for path in ["/favicon.svg", "/logo.svg"] {
        let resp = app
            .clone()
            .oneshot(Request::get(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK, "expected 200 for {path}");
        let ct = resp
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        assert!(ct.contains("image/svg+xml"), "unexpected content-type for {path}: {ct}");
        let body = axum::body::to_bytes(resp.into_body(), 1024 * 1024)
            .await
            .unwrap();
        let txt = std::str::from_utf8(&body).unwrap();
        assert!(txt.contains("<svg"), "expected SVG markup for {path}");
    }
}
