use digitalterrakey_crypto::compute_maritime_drop_fragment;
use digitalterrakey_domain::{Lighthouse, LighthouseDropEvent, MaritimeDropKind, PingCurrent, TwoCharFragment};
use serde_json::Value;
use sha2::{Digest, Sha256};

pub fn seed_default_lighthouses() -> Vec<Lighthouse> {
    let f0 = TwoCharFragment::new('0', 'a').expect("valid init fragment");
    vec![
        Lighthouse { lighthouse_id: "LH-MXZLO".into(), name: "Faro Puerto de Manzanillo".into(), port_unlocode: "MXZLO".into(), country_code: "MX".into(), customs_authority: "ANAM/VUCEM".into(), lat: 19.0544, lon: -104.3188, range_km: 120.0, last_fragment: f0.clone(), updated_at_ms: 0 },
        Lighthouse { lighthouse_id: "LH-MXVER".into(), name: "Faro Puerto de Veracruz".into(), port_unlocode: "MXVER".into(), country_code: "MX".into(), customs_authority: "ANAM/VUCEM".into(), lat: 19.2006, lon: -96.1342, range_km: 120.0, last_fragment: f0.clone(), updated_at_ms: 0 },
        Lighthouse { lighthouse_id: "LH-USLAX".into(), name: "Port of Los Angeles Lighthouse".into(), port_unlocode: "USLAX".into(), country_code: "US".into(), customs_authority: "US-CBP".into(), lat: 33.7405, lon: -118.2720, range_km: 150.0, last_fragment: f0.clone(), updated_at_ms: 0 },
        Lighthouse { lighthouse_id: "LH-NLRTM".into(), name: "Europort Rotterdam Lighthouse".into(), port_unlocode: "NLRTM".into(), country_code: "NL".into(), customs_authority: "EU-Customs".into(), lat: 51.9489, lon: 4.1398, range_km: 150.0, last_fragment: f0.clone(), updated_at_ms: 0 },
        Lighthouse { lighthouse_id: "LH-SGSIN".into(), name: "Raffles Strait Singapore Lighthouse".into(), port_unlocode: "SGSIN".into(), country_code: "SG".into(), customs_authority: "Singapore-Customs".into(), lat: 1.1604, lon: 103.7406, range_km: 150.0, last_fragment: f0.clone(), updated_at_ms: 0 },
        Lighthouse { lighthouse_id: "LH-FIHEL".into(), name: "Harmaja Helsinki Lighthouse".into(), port_unlocode: "FIHEL".into(), country_code: "FI".into(), customs_authority: "Finland-Tulli".into(), lat: 60.1050, lon: 24.9748, range_km: 150.0, last_fragment: f0, updated_at_ms: 0 },
    ]
}

fn nearest_lighthouse(lat: f64, lon: f64, lighthouses: &[Lighthouse]) -> Option<&Lighthouse> {
    lighthouses.iter().min_by(|a, b| {
        let da = (a.lat - lat).powi(2) + (a.lon - lon).powi(2);
        let db = (b.lat - lat).powi(2) + (b.lon - lon).powi(2);
        da.total_cmp(&db)
    })
}

pub fn seed_default_ping_targets() -> Vec<(&'static str, &'static str, &'static str, f64, f64)> {
    vec![
        ("PING-MICROSOFT", "Microsoft", "https://www.microsoft.com", 47.6423, -122.1391),
        ("PING-DISNEY", "Disney", "https://www.disney.com", 34.1561, -118.3250),
        ("PING-CLOUDFLARE", "Cloudflare", "https://1.1.1.1", 37.7801, -122.3905),
        ("PING-WIKIMEDIA", "Wikimedia", "https://www.wikimedia.org", 37.7897, -122.4000),
    ]
}

pub async fn probe_http_ping_current(
    client: &reqwest::Client,
    target_id: &str,
    org_group: &str,
    url: &str,
    lat: f64,
    lon: f64,
) -> PingCurrent {
    let start = std::time::Instant::now();
    let is_up = client
        .head(url)
        .send()
        .await
        .map(|r| r.status().is_success() || r.status().is_redirection())
        .unwrap_or(false);
    let rtt_ms = start.elapsed().as_secs_f64() * 1000.0;
    let tide_height_index = (rtt_ms / 100.0).clamp(0.1, 10.0);
    let current_knots = (rtt_ms / 25.0).clamp(0.5, 40.0);
    let probed_at_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let fragment = digitalterrakey_crypto::compute_ping_current_fragment(
        target_id,
        org_group,
        rtt_ms,
        is_up,
        probed_at_ms,
    );
    PingCurrent {
        target_id: target_id.to_string(),
        org_group: org_group.to_string(),
        url: url.to_string(),
        lat,
        lon,
        is_up,
        rtt_ms,
        tide_height_index,
        current_knots,
        fragment,
        probed_at_ms,
    }
}

pub async fn fetch_digitraffic_ais(
    client: &reqwest::Client,
    url: &str,
    lighthouses: &[Lighthouse],
) -> Result<Vec<LighthouseDropEvent>, String> {
    let bytes = client
        .get(url)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;
    let json: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    if let Some(features) = json.get("features").and_then(|f| f.as_array()) {
        for feat in features.iter().take(25) {
            let coords = feat
                .get("geometry")
                .and_then(|g| g.get("coordinates"))
                .and_then(|c| c.as_array());
            let (lon, lat) = match coords {
                Some(c) if c.len() >= 2 => (c[0].as_f64().unwrap_or(24.97), c[1].as_f64().unwrap_or(60.10)),
                _ => (24.97, 60.10),
            };
            let Some(lh) = nearest_lighthouse(lat, lon, lighthouses) else {
                continue;
            };
            let mmsi = feat.get("mmsi").and_then(|v| v.as_u64()).unwrap_or(0);
            let ts = feat
                .get("properties")
                .and_then(|p| p.get("timestampExternal"))
                .and_then(|t| t.as_i64())
                .unwrap_or(0);
            let raw = feat.to_string();
            let digest_hex = hex::encode(Sha256::digest(raw.as_bytes()));
            let vessel_ref = format!("MMSI-{mmsi}");
            let frag = compute_maritime_drop_fragment(
                &lh.lighthouse_id,
                &lh.port_unlocode,
                MaritimeDropKind::AisPosition,
                &vessel_ref,
                &digest_hex,
                ts,
            );
            out.push(LighthouseDropEvent {
                arrival_id: format!("ais-{mmsi}-{ts}"),
                lighthouse_id: lh.lighthouse_id.clone(),
                port_unlocode: lh.port_unlocode.clone(),
                lat: lh.lat,
                lon: lh.lon,
                vessel_ref,
                drop_kind: MaritimeDropKind::AisPosition,
                customs_ref_hash: None,
                payload_digest_hex: digest_hex,
                fragment: frag,
                docked_at_ms: ts,
            });
        }
    }
    Ok(out)
}
