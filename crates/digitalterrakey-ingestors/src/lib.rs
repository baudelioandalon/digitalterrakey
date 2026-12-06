pub mod buoys;
pub mod circuit;
pub mod facecheck;
pub mod maritime;
pub mod tide;

pub use buoys::*;
pub use circuit::*;
pub use facecheck::*;
pub use maritime::*;
pub use tide::*;

use digitalterrakey_domain::{
    BioPulseTickEvent, BuoyOrigin, BuoySourceKind, BuoyTelemetry, KrakenAlert,
    LighthouseDropEvent, PingCurrent, TideEvent,
};

#[derive(Debug, Clone)]
pub enum IngestMessage {
    Buoy(BuoyTelemetry),
    Tide(TideEvent),
    Bio(BioPulseTickEvent),
    Maritime(LighthouseDropEvent),
    Kraken(KrakenAlert),
    PingCurrent(PingCurrent),
}

pub fn seed_default_buoys() -> Vec<BuoyOrigin> {
    vec![
        BuoyOrigin { buoy_id: "NDBC-46026".into(), name: "San Francisco Offshore".into(), source_kind: BuoySourceKind::NoaaNdbc, lat: 37.755, lon: -122.839 },
        BuoyOrigin { buoy_id: "NDBC-42001".into(), name: "Mid Gulf of Mexico".into(), source_kind: BuoySourceKind::NoaaNdbc, lat: 25.926, lon: -89.662 },
        BuoyOrigin { buoy_id: "NDBC-41009".into(), name: "Canaveral East".into(), source_kind: BuoySourceKind::NoaaNdbc, lat: 28.508, lon: -80.185 },
        BuoyOrigin { buoy_id: "COOPS-9414290".into(), name: "Golden Gate Tide Gauge".into(), source_kind: BuoySourceKind::NoaaCoOps, lat: 37.806, lon: -122.465 },
        BuoyOrigin { buoy_id: "METEO-GDL".into(), name: "Guadalajara Terrestrial Anchor".into(), source_kind: BuoySourceKind::OpenMeteo, lat: 20.6597, lon: -103.3496 },
        BuoyOrigin { buoy_id: "METEO-TOKYO".into(), name: "Tokyo Bay Weather Anchor".into(), source_kind: BuoySourceKind::OpenMeteo, lat: 35.6762, lon: 139.6503 },
        BuoyOrigin { buoy_id: "METEO-MADRID".into(), name: "Iberia Weather Anchor".into(), source_kind: BuoySourceKind::OpenMeteo, lat: 40.4168, lon: -3.7038 },
        BuoyOrigin { buoy_id: "USGS-RING-FIRE".into(), name: "Circum-Pacific Seismic Anchor".into(), source_kind: BuoySourceKind::UsgsSeismic, lat: 19.4326, lon: -99.1332 },
    ]
}

#[cfg(test)]
mod part1_tests {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[test]
    fn circuit_breaker_opens_after_five_failures_and_recovers_after_cooldown() {
        let mut cb = CircuitBreaker::new(5, 60);
        assert!(cb.allow_request(100));
        for i in 0..5 {
            cb.record_failure(100 + i);
        }
        assert_eq!(cb.status(), ConnectorStatus::CircuitOpen);
        assert!(!cb.allow_request(120));
        assert!(cb.allow_request(165)); // cooldown elapsed -> half-open probe allowed
        cb.record_success();
        assert_eq!(cb.status(), ConnectorStatus::Healthy);
    }

    #[tokio::test]
    async fn buoy_fetchers_parse_mocked_noaa_openmeteo_and_usgs() {
        let server = MockServer::start().await;

        let ndbc_sample = "#YY  MM DD hh mm WDIR WSPD GST  WVHT   DPD   APD MWD   PRES  ATMP  WTMP\n\
                           #yr  mo dy hr mn degT m/s  m/s     m   sec   sec degT   hPa  degC  degC\n\
                           2026 12 06 12 00 280  6.2  8.1  1.80  11.0   7.2 290 1016.4  15.2  14.1\n";
        Mock::given(method("GET")).and(path("/ndbc"))
            .respond_with(ResponseTemplate::new(200).set_body_string(ndbc_sample))
            .mount(&server).await;

        Mock::given(method("GET")).and(path("/coops"))
            .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"data":[{"t":"2026-12-06 12:00","v":"1.425"}]}"#))
            .mount(&server).await;

        Mock::given(method("GET")).and(path("/meteo"))
            .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"current":{"temperature_2m":21.5,"wind_speed_10m":4.2,"surface_pressure":1014.8}}"#))
            .mount(&server).await;

        Mock::given(method("GET")).and(path("/usgs"))
            .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"features":[{"id":"us7000","properties":{"mag":4.7,"time":1796558400000}}]}"#))
            .mount(&server).await;

        let client = reqwest::Client::builder().timeout(std::time::Duration::from_secs(5)).build().unwrap();
        let ndbc = fetch_ndbc_buoy(&client, &format!("{}/ndbc", server.uri()), "NDBC-46026").await.unwrap();
        assert_eq!(ndbc.wave_height_m, Some(1.8));
        assert_eq!(ndbc.pressure_hpa, Some(1016.4));

        let coops = fetch_coops_tide(&client, &format!("{}/coops", server.uri()), "COOPS-9414290").await.unwrap();
        assert_eq!(coops.tide_level_m, Some(1.425));

        let meteo = fetch_open_meteo(&client, &format!("{}/meteo", server.uri()), "METEO-GDL").await.unwrap();
        assert_eq!(meteo.temperature_c, Some(21.5));

        let usgs = fetch_usgs_seismic(&client, &format!("{}/usgs", server.uri()), "USGS-RING-FIRE").await.unwrap();
        assert!(!usgs.raw_payload_bytes.is_empty());
    }

    #[test]
    fn circuit_breaker_reports_degraded_and_clamped_backoff() {
        let mut cb = CircuitBreaker::new(3, 30);
        assert_eq!(cb.status(), ConnectorStatus::Healthy);
        assert_eq!(cb.backoff_secs(), 2);

        cb.record_failure(10);
        assert_eq!(cb.status(), ConnectorStatus::Degraded);
        assert_eq!(cb.backoff_secs(), 2);

        cb.record_failure(11);
        assert_eq!(cb.status(), ConnectorStatus::Degraded);
        assert_eq!(cb.backoff_secs(), 4);

        cb.record_failure(12);
        assert_eq!(cb.status(), ConnectorStatus::CircuitOpen);
        assert_eq!(cb.backoff_secs(), 8);

        for t in 13..20 {
            cb.record_failure(t);
        }
        assert_eq!(cb.backoff_secs(), 32);
    }

    #[test]
    fn parse_ndbc_realtime_ignores_sentinels_and_short_lines() {
        let body = "#YY MM DD hh mm WDIR WSPD GST WVHT DPD APD MWD PRES ATMP WTMP\n\
                    2026 12 06 12 00 280 MM 8.1 99.00 11.0 7.2 290 999 15.2 MM\n";
        let parsed = parse_ndbc_realtime("NDBC-TEST", body, 12345).unwrap();
        assert_eq!(parsed.observed_at_ms, 12345);
        assert_eq!(parsed.wind_speed_mps, None);
        assert_eq!(parsed.wave_height_m, None);
        assert_eq!(parsed.dominant_period_s, Some(11.0));
        assert_eq!(parsed.pressure_hpa, None);
        assert_eq!(parsed.temperature_c, None);

        assert!(parse_ndbc_realtime("NDBC-TEST", "# header only\n2026 12 06\n", 12345).is_none());
        assert_eq!(seed_default_buoys().len(), 8);
    }

    #[tokio::test]
    async fn buoy_fetchers_propagate_http_error_status() {
        let server = MockServer::start().await;
        Mock::given(method("GET")).and(path("/err"))
            .respond_with(ResponseTemplate::new(503))
            .mount(&server).await;

        let client = reqwest::Client::builder().timeout(std::time::Duration::from_secs(5)).build().unwrap();
        assert!(fetch_ndbc_buoy(&client, &format!("{}/err", server.uri()), "B1").await.is_err());
        assert!(fetch_coops_tide(&client, &format!("{}/err", server.uri()), "B2").await.is_err());
        assert!(fetch_open_meteo(&client, &format!("{}/err", server.uri()), "B3").await.is_err());
        assert!(fetch_usgs_seismic(&client, &format!("{}/err", server.uri()), "B4").await.is_err());
    }
}

#[cfg(test)]
mod part2_tests {
    use super::*;
    use hmac::{Hmac, Mac};
    use sha2::Sha256;
    use std::collections::HashMap;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn sign_fc(secret: &str, ts: i64, body: &[u8]) -> String {
        let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(ts.to_string().as_bytes());
        mac.update(b".");
        mac.update(body);
        hex::encode(mac.finalize().into_bytes())
    }

    #[test]
    fn facecheck_verifier_accepts_valid_and_rejects_bad_hmac_replay_and_pii() {
        let mut secrets = HashMap::new();
        secrets.insert("fc-prod-1".to_string(), "super-secret-hmac-key".to_string());
        let mut verifier = FaceCheckVerifier::new(secrets);

        let body = br#"{"fish_id":"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef","event_kind":"heartbeat","identity_tier":"kyc_id_verified","event_hash":"evt-hash-999","coarse_region":{"lat":20.66,"lon":-103.35,"precision_km":25.0},"occurred_at_ms":1700000000000}"#;
        let now = 1_700_000_010_i64;
        let sig = sign_fc("super-secret-hmac-key", now, body);

        let bio = verifier.verify_and_extract("fc-prod-1", now, &sig, body, now).unwrap();
        assert_eq!(bio.fragment.as_str().len(), 2);
        assert_eq!(bio.identity_tier, digitalterrakey_domain::IdentityTier::KycIdVerified);

        // Replay same event_hash -> ReplayDetected
        assert_eq!(
            verifier.verify_and_extract("fc-prod-1", now, &sig, body, now).unwrap_err(),
            FaceCheckRejectReason::ReplayDetected
        );

        // Expired timestamp (>60s) -> ReplayDetected
        let old_ts = now - 120;
        let old_sig = sign_fc("super-secret-hmac-key", old_ts, body);
        assert_eq!(
            verifier.verify_and_extract("fc-prod-1", old_ts, &old_sig, body, now).unwrap_err(),
            FaceCheckRejectReason::ReplayDetected
        );

        // Invalid signature -> InvalidSignature
        assert_eq!(
            verifier.verify_and_extract("fc-prod-1", now, &"00".repeat(32), body, now).unwrap_err(),
            FaceCheckRejectReason::InvalidSignature
        );

        // PII extra field -> PrivacyViolation
        let pii_body = br#"{"fish_id":"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef","event_kind":"birth","event_hash":"evt-pii","occurred_at_ms":1700000000000,"full_name":"Alice"}"#;
        let pii_sig = sign_fc("super-secret-hmac-key", now, pii_body);
        assert_eq!(
            verifier.verify_and_extract("fc-prod-1", now, &pii_sig, pii_body, now).unwrap_err(),
            FaceCheckRejectReason::PrivacyViolation
        );
    }

    #[tokio::test]
    async fn tide_parsers_extract_two_char_fragments_from_gdelt_wikimedia_and_rss() {
        let server = MockServer::start().await;
        Mock::given(method("GET")).and(path("/gdelt"))
            .respond_with(ResponseTemplate::new(200).set_body_string(
                r#"{"articles":[{"url":"https://example.org/a","title":"Ocean currents shift"},{"url":"https://example.org/b","title":"Solar flare detected"}]}"#
            ))
            .mount(&server).await;

        let client = reqwest::Client::new();
        let gdelt = fetch_gdelt_tide(&client, &format!("{}/gdelt", server.uri())).await.unwrap();
        assert_eq!(gdelt.len(), 2);

        let sse = "event: message\ndata: {\"id\":1,\"title\":\"Main_Page\"}\n\ndata: {\"id\":2,\"title\":\"Ocean\"}\n\n";
        let wiki = parse_wikimedia_sse_chunk(sse);
        assert_eq!(wiki.len(), 2);

        let rss = "<rss><channel><item><title>Storm alert</title><link>https://news.test/1</link></item></channel></rss>";
        let rss_events = parse_rss_items("rss-global", rss);
        assert_eq!(rss_events.len(), 1);

        Mock::given(method("GET")).and(path("/ais"))
            .respond_with(ResponseTemplate::new(200).set_body_string(
                r#"{"features":[{"mmsi":230123456,"geometry":{"coordinates":[24.94,60.16]},"properties":{"sog":12.4,"cog":180.0,"timestampExternal":1700000000000}}]}"#
            ))
            .mount(&server).await;
        let lhs = seed_default_lighthouses();
        let drops = fetch_digitraffic_ais(&client, &format!("{}/ais", server.uri()), &lhs).await.unwrap();
        assert_eq!(drops.len(), 1);
        assert_eq!(drops[0].port_unlocode, "FIHEL");
    }

    #[tokio::test]
    async fn ping_current_probe_reports_up_and_down_states_with_two_char_fragment() {
        let server = MockServer::start().await;
        Mock::given(method("HEAD")).and(path("/up"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&server).await;
        Mock::given(method("HEAD")).and(path("/down"))
            .respond_with(ResponseTemplate::new(503))
            .mount(&server).await;

        let client = reqwest::Client::builder().timeout(std::time::Duration::from_secs(5)).build().unwrap();
        let up = probe_http_ping_current(
            &client,
            "PING-TEST-UP",
            "TestOrg",
            &format!("{}/up", server.uri()),
            20.66,
            -103.35,
        ).await;
        assert!(up.is_up);
        assert!(up.rtt_ms >= 0.0);
        assert!((0.1..=10.0).contains(&up.tide_height_index));
        assert!((0.5..=40.0).contains(&up.current_knots));
        assert_eq!(up.fragment.as_str().len(), 2);

        let down = probe_http_ping_current(
            &client,
            "PING-TEST-DOWN",
            "TestOrg",
            &format!("{}/down", server.uri()),
            20.66,
            -103.35,
        ).await;
        assert!(!down.is_up);
        assert!(down.rtt_ms >= 0.0);
        assert!((0.1..=10.0).contains(&down.tide_height_index));
        assert!((0.5..=40.0).contains(&down.current_knots));
        assert_eq!(down.fragment.as_str().len(), 2);
    }
}
