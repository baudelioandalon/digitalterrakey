use digitalterrakey_domain::BuoyTelemetry;
use serde_json::Value;
use std::time::{SystemTime, UNIX_EPOCH};

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn parse_opt_f64(token: Option<&&str>) -> Option<f64> {
    let s = *token?;
    if s == "MM" || s == "999" || s == "99.00" {
        None
    } else {
        s.parse::<f64>().ok()
    }
}

async fn get_ok(client: &reqwest::Client, url: &str) -> Result<reqwest::Response, String> {
    client
        .get(url)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())
}

async fn fetch_json_with_raw(
    client: &reqwest::Client,
    url: &str,
) -> Result<(Vec<u8>, Value), String> {
    let bytes = get_ok(client, url)
        .await?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;
    let json: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    Ok((bytes.to_vec(), json))
}

pub fn parse_ndbc_realtime(buoy_id: &str, body: &str, observed_at_ms: i64) -> Option<BuoyTelemetry> {
    let data_line = body
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('#'))?;
    let cols: Vec<&str> = data_line.split_whitespace().collect();
    if cols.len() < 15 {
        return None;
    }
    Some(BuoyTelemetry {
        buoy_id: buoy_id.to_string(),
        observed_at_ms,
        wind_speed_mps: parse_opt_f64(cols.get(6)),
        wave_height_m: parse_opt_f64(cols.get(8)),
        dominant_period_s: parse_opt_f64(cols.get(9)),
        tide_level_m: None,
        pressure_hpa: parse_opt_f64(cols.get(12)),
        temperature_c: parse_opt_f64(cols.get(14)),
        raw_payload_bytes: data_line.as_bytes().to_vec(),
    })
}

pub async fn fetch_ndbc_buoy(
    client: &reqwest::Client,
    url: &str,
    buoy_id: &str,
) -> Result<BuoyTelemetry, String> {
    let text = get_ok(client, url)
        .await?
        .text()
        .await
        .map_err(|e| e.to_string())?;
    parse_ndbc_realtime(buoy_id, &text, now_ms()).ok_or_else(|| "empty NDBC telemetry".into())
}

pub async fn fetch_coops_tide(
    client: &reqwest::Client,
    url: &str,
    buoy_id: &str,
) -> Result<BuoyTelemetry, String> {
    let (raw_payload_bytes, json) = fetch_json_with_raw(client, url).await?;
    let tide_val = json
        .get("data")
        .and_then(|d| d.as_array())
        .and_then(|arr| arr.last())
        .and_then(|item| item.get("v"))
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse::<f64>().ok());
    Ok(BuoyTelemetry {
        buoy_id: buoy_id.to_string(),
        observed_at_ms: now_ms(),
        wave_height_m: None,
        dominant_period_s: None,
        tide_level_m: tide_val,
        pressure_hpa: None,
        wind_speed_mps: None,
        temperature_c: None,
        raw_payload_bytes,
    })
}

pub async fn fetch_open_meteo(
    client: &reqwest::Client,
    url: &str,
    buoy_id: &str,
) -> Result<BuoyTelemetry, String> {
    let (raw_payload_bytes, json) = fetch_json_with_raw(client, url).await?;
    let cur = json.get("current");
    Ok(BuoyTelemetry {
        buoy_id: buoy_id.to_string(),
        observed_at_ms: now_ms(),
        wave_height_m: None,
        dominant_period_s: None,
        tide_level_m: None,
        pressure_hpa: cur.and_then(|c| c.get("surface_pressure")).and_then(|v| v.as_f64()),
        wind_speed_mps: cur.and_then(|c| c.get("wind_speed_10m")).and_then(|v| v.as_f64()),
        temperature_c: cur.and_then(|c| c.get("temperature_2m")).and_then(|v| v.as_f64()),
        raw_payload_bytes,
    })
}

pub async fn fetch_usgs_seismic(
    client: &reqwest::Client,
    url: &str,
    buoy_id: &str,
) -> Result<BuoyTelemetry, String> {
    let (raw_payload_bytes, _json) = fetch_json_with_raw(client, url).await?;
    Ok(BuoyTelemetry {
        buoy_id: buoy_id.to_string(),
        observed_at_ms: now_ms(),
        wave_height_m: None,
        dominant_period_s: None,
        tide_level_m: None,
        pressure_hpa: None,
        wind_speed_mps: None,
        temperature_c: None,
        raw_payload_bytes,
    })
}
