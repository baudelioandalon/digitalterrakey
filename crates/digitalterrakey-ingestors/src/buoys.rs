use digitalterrakey_domain::{BuoyOrigin, BuoySourceKind, BuoyTelemetry};
use serde_json::Value;
use std::time::{SystemTime, UNIX_EPOCH};

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn valid_coords(lat: f64, lon: f64) -> bool {
    lat.is_finite() && (-90.0..=90.0).contains(&lat) && lon.is_finite() && (-180.0..=180.0).contains(&lon)
}

fn parse_opt_f64(token: Option<&&str>) -> Option<f64> {
    let s = *token?;
    if s == "MM" || s == "999" || s == "99.00" {
        None
    } else {
        s.parse::<f64>().ok().filter(|v| v.is_finite())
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

/// Parses NOAA NDBC `latest_obs.txt` bulk rows into validated `(BuoyOrigin, BuoyTelemetry)` pairs.
pub fn parse_ndbc_latest_obs_bulk(
    body: &str,
    observed_at_ms: i64,
    max_items: usize,
) -> Vec<(BuoyOrigin, BuoyTelemetry)> {
    if max_items == 0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for raw_line in body.lines() {
        if out.len() >= max_items {
            break;
        }
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 8 {
            continue;
        }
        let stn = cols[0];
        if stn.is_empty() {
            continue;
        }
        let Ok(lat) = cols[1].parse::<f64>() else {
            continue;
        };
        let Ok(lon) = cols[2].parse::<f64>() else {
            continue;
        };
        if !valid_coords(lat, lon) {
            continue;
        }
        let buoy_id = format!("NDBC-{stn}");
        let origin = BuoyOrigin {
            buoy_id: buoy_id.clone(),
            name: format!("NDBC {stn}"),
            source_kind: BuoySourceKind::NoaaNdbc,
            lat,
            lon,
        };
        let telemetry = BuoyTelemetry {
            buoy_id,
            observed_at_ms,
            wind_speed_mps: parse_opt_f64(cols.get(9)),
            wave_height_m: parse_opt_f64(cols.get(11)),
            dominant_period_s: parse_opt_f64(cols.get(12)),
            tide_level_m: None,
            pressure_hpa: parse_opt_f64(cols.get(15)),
            temperature_c: parse_opt_f64(cols.get(18)).or_else(|| parse_opt_f64(cols.get(17))),
            raw_payload_bytes: line.as_bytes().to_vec(),
        };
        out.push((origin, telemetry));
    }
    out
}

/// Fetches and parses NOAA NDBC `latest_obs.txt` bulk observations.
pub async fn fetch_ndbc_latest_obs_bulk(
    client: &reqwest::Client,
    url: &str,
    max_items: usize,
) -> Result<Vec<(BuoyOrigin, BuoyTelemetry)>, String> {
    let text = get_ok(client, url)
        .await?
        .text()
        .await
        .map_err(|e| e.to_string())?;
    Ok(parse_ndbc_latest_obs_bulk(&text, now_ms(), max_items))
}

/// Parses NOAA CO-OPS station metadata JSON into validated `(BuoyOrigin, BuoyTelemetry)` pairs.
pub fn parse_coops_stations_bulk(
    json: &Value,
    observed_at_ms: i64,
    max_items: usize,
) -> Vec<(BuoyOrigin, BuoyTelemetry)> {
    if max_items == 0 {
        return Vec::new();
    }
    let Some(stations) = json.get("stations").and_then(|s| s.as_array()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for station in stations {
        if out.len() >= max_items {
            break;
        }
        let Some(id) = station
            .get("id")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        let Some(lat) = station.get("lat").and_then(|v| v.as_f64()) else {
            continue;
        };
        let Some(lon) = station
            .get("lng")
            .or_else(|| station.get("lon"))
            .and_then(|v| v.as_f64())
        else {
            continue;
        };
        if !valid_coords(lat, lon) {
            continue;
        }
        let buoy_id = format!("COOPS-{id}");
        let name = station
            .get("name")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| buoy_id.clone());
        let origin = BuoyOrigin {
            buoy_id: buoy_id.clone(),
            name,
            source_kind: BuoySourceKind::NoaaCoOps,
            lat,
            lon,
        };
        let telemetry = BuoyTelemetry {
            buoy_id,
            observed_at_ms,
            wave_height_m: None,
            dominant_period_s: None,
            tide_level_m: None,
            pressure_hpa: None,
            wind_speed_mps: None,
            temperature_c: None,
            raw_payload_bytes: serde_json::to_vec(station).unwrap_or_default(),
        };
        out.push((origin, telemetry));
    }
    out
}

/// Fetches and parses NOAA CO-OPS station metadata bulk JSON.
pub async fn fetch_coops_stations_bulk(
    client: &reqwest::Client,
    url: &str,
    max_items: usize,
) -> Result<Vec<(BuoyOrigin, BuoyTelemetry)>, String> {
    let (_raw, json) = fetch_json_with_raw(client, url).await?;
    Ok(parse_coops_stations_bulk(&json, now_ms(), max_items))
}

/// Parses USGS `all_hour.geojson` features into validated `(BuoyOrigin, BuoyTelemetry)` pairs.
pub fn parse_usgs_all_hour_bulk(
    json: &Value,
    observed_at_ms: i64,
    max_items: usize,
) -> Vec<(BuoyOrigin, BuoyTelemetry)> {
    if max_items == 0 {
        return Vec::new();
    }
    let Some(features) = json.get("features").and_then(|f| f.as_array()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for feat in features {
        if out.len() >= max_items {
            break;
        }
        let Some(id) = feat
            .get("id")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        let Some(coords) = feat
            .pointer("/geometry/coordinates")
            .and_then(|v| v.as_array())
        else {
            continue;
        };
        let Some(lon) = coords.first().and_then(|v| v.as_f64()) else {
            continue;
        };
        let Some(lat) = coords.get(1).and_then(|v| v.as_f64()) else {
            continue;
        };
        if !valid_coords(lat, lon) {
            continue;
        }
        let buoy_id = format!("USGS-{id}");
        let name = feat
            .pointer("/properties/place")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| buoy_id.clone());
        let feature_observed_at_ms = feat
            .pointer("/properties/time")
            .and_then(|v| v.as_i64())
            .filter(|&t| t > 0)
            .unwrap_or(observed_at_ms);
        let origin = BuoyOrigin {
            buoy_id: buoy_id.clone(),
            name,
            source_kind: BuoySourceKind::UsgsSeismic,
            lat,
            lon,
        };
        let telemetry = BuoyTelemetry {
            buoy_id,
            observed_at_ms: feature_observed_at_ms,
            wave_height_m: None,
            dominant_period_s: None,
            tide_level_m: None,
            pressure_hpa: None,
            wind_speed_mps: None,
            temperature_c: None,
            raw_payload_bytes: serde_json::to_vec(feat).unwrap_or_default(),
        };
        out.push((origin, telemetry));
    }
    out
}

/// Fetches and parses USGS `all_hour.geojson` bulk seismic feed.
pub async fn fetch_usgs_all_hour_bulk(
    client: &reqwest::Client,
    url: &str,
    max_items: usize,
) -> Result<Vec<(BuoyOrigin, BuoyTelemetry)>, String> {
    let (_raw, json) = fetch_json_with_raw(client, url).await?;
    Ok(parse_usgs_all_hour_bulk(&json, now_ms(), max_items))
}
