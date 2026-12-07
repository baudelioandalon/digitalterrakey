use crate::{
    fetch_coops_stations_bulk, fetch_coops_tide, fetch_ndbc_buoy, fetch_ndbc_latest_obs_bulk,
    fetch_open_meteo, fetch_usgs_all_hour_bulk, fetch_usgs_seismic, CircuitBreaker, IngestMessage,
};
use digitalterrakey_crypto::compute_tide_event_fragment;
use digitalterrakey_domain::{TideEvent, TideSourceKind};
use serde_json::Value;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::mpsc::Sender;
use tokio::task::JoinHandle;

#[derive(Clone, Copy)]
enum BulkFeedKind {
    Ndbc,
    Coops,
    Usgs,
}

fn spawn_bulk_buoy_poller(
    client: reqwest::Client,
    tx: Sender<IngestMessage>,
    kind: BulkFeedKind,
    url: &'static str,
    interval_secs: u64,
    max_items: usize,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        let mut cb = CircuitBreaker::new(5, 60);
        loop {
            if cb.allow_request(now_sec()) {
                let res = match kind {
                    BulkFeedKind::Ndbc => {
                        fetch_ndbc_latest_obs_bulk(&client, url, max_items).await
                    }
                    BulkFeedKind::Coops => {
                        fetch_coops_stations_bulk(&client, url, max_items).await
                    }
                    BulkFeedKind::Usgs => {
                        fetch_usgs_all_hour_bulk(&client, url, max_items).await
                    }
                };
                match res {
                    Ok(items) if !items.is_empty() => {
                        cb.record_success();
                        for (origin, tel) in items {
                            let _ = tx.try_send(IngestMessage::BuoyOriginAndTelemetry(origin, tel));
                        }
                    }
                    _ => cb.record_failure(now_sec()),
                }
            }
            tokio::time::sleep(Duration::from_secs(cb.backoff_secs().max(interval_secs))).await;
        }
    })
}

fn now_ns() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0)
}

fn now_sec() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub async fn fetch_gdelt_tide(client: &reqwest::Client, url: &str) -> Result<Vec<TideEvent>, String> {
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
    let ts = now_ns();
    let mut out = Vec::new();
    if let Some(articles) = json.get("articles").and_then(|a| a.as_array()) {
        for (i, art) in articles.iter().enumerate() {
            let raw = art.to_string();
            let frag = compute_tide_event_fragment("gdelt", raw.as_bytes(), ts + i as u64);
            out.push(TideEvent {
                source_kind: TideSourceKind::Gdelt,
                source_id: "gdelt".into(),
                lat: None,
                lon: None,
                fetched_at_ns: ts + i as u64,
                fragment: frag,
            });
        }
    }
    Ok(out)
}

pub fn parse_wikimedia_sse_chunk(chunk: &str) -> Vec<TideEvent> {
    let ts = now_ns();
    chunk
        .lines()
        .enumerate()
        .filter_map(|(i, line)| line.strip_prefix("data:").map(|d| (i, d.trim())))
        .filter(|(_, d)| !d.is_empty())
        .map(|(i, data)| TideEvent {
            source_kind: TideSourceKind::WikimediaSse,
            source_id: "wikimedia-sse".into(),
            lat: None,
            lon: None,
            fetched_at_ns: ts + i as u64,
            fragment: compute_tide_event_fragment("wikimedia-sse", data.as_bytes(), ts + i as u64),
        })
        .collect()
}

pub fn parse_rss_items(source_id: &str, xml: &str) -> Vec<TideEvent> {
    let ts = now_ns();
    let mut out = Vec::new();
    for (i, segment) in xml.split("<item>").skip(1).enumerate() {
        let item_body = segment.split("</item>").next().unwrap_or(segment);
        let frag = compute_tide_event_fragment(source_id, item_body.as_bytes(), ts + i as u64);
        out.push(TideEvent {
            source_kind: TideSourceKind::RssAtom,
            source_id: source_id.to_string(),
            lat: None,
            lon: None,
            fetched_at_ns: ts + i as u64,
            fragment: frag,
        });
    }
    out
}

pub fn spawn_live_ingestors(tx: Sender<IngestMessage>) -> Vec<JoinHandle<()>> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .user_agent("DigitalTerraKey-Core/1.0.0")
        .build()
        .expect("http client");

    let mut handles = Vec::new();

    // Physical buoys poller (every 120s)
    let c1 = client.clone();
    let tx1 = tx.clone();
    handles.push(tokio::spawn(async move {
        let mut cb = CircuitBreaker::new(5, 60);
        loop {
            if cb.allow_request(now_sec()) {
                let mut ok_any = false;
                for (id, url) in [
                    ("NDBC-46026", "https://www.ndbc.noaa.gov/data/realtime2/46026.txt"),
                    ("NDBC-42001", "https://www.ndbc.noaa.gov/data/realtime2/42001.txt"),
                    ("NDBC-41009", "https://www.ndbc.noaa.gov/data/realtime2/41009.txt"),
                ] {
                    if let Ok(tel) = fetch_ndbc_buoy(&c1, url, id).await {
                        let _ = tx1.try_send(IngestMessage::Buoy(tel));
                        ok_any = true;
                    }
                }
                if let Ok(tel) = fetch_coops_tide(
                    &c1,
                    "https://api.tidesandcurrents.noaa.gov/api/prod/datagetter?date=latest&station=9414290&product=water_level&datum=MLLW&units=metric&time_zone=gmt&format=json",
                    "COOPS-9414290",
                ).await {
                    let _ = tx1.try_send(IngestMessage::Buoy(tel));
                    ok_any = true;
                }
                for (id, lat, lon) in [
                    ("METEO-GDL", 20.6597, -103.3496),
                    ("METEO-TOKYO", 35.6762, 139.6503),
                    ("METEO-MADRID", 40.4168, -3.7038),
                ] {
                    let url = format!("https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}&current=temperature_2m,wind_speed_10m,surface_pressure");
                    if let Ok(tel) = fetch_open_meteo(&c1, &url, id).await {
                        let _ = tx1.try_send(IngestMessage::Buoy(tel));
                        ok_any = true;
                    }
                }
                if let Ok(tel) = fetch_usgs_seismic(
                    &c1,
                    "https://earthquake.usgs.gov/earthquakes/feed/v1.0/summary/all_hour.geojson",
                    "USGS-RING-FIRE",
                ).await {
                    let _ = tx1.try_send(IngestMessage::Buoy(tel));
                    ok_any = true;
                }
                if ok_any { cb.record_success(); } else { cb.record_failure(now_sec()); }
            }
            tokio::time::sleep(Duration::from_secs(120)).await;
        }
    }));

    // Digital tide poller (GDELT every 10s)
    let c2 = client.clone();
    let tx2 = tx.clone();
    handles.push(tokio::spawn(async move {
        let mut cb = CircuitBreaker::new(5, 60);
        let url = "https://api.gdeltproject.org/api/v2/doc/doc?query=sourcelang:eng%20OR%20sourcelang:spa&mode=artlist&maxrecords=30&format=json";
        loop {
            if cb.allow_request(now_sec()) {
                match fetch_gdelt_tide(&c2, url).await {
                    Ok(events) if !events.is_empty() => {
                        cb.record_success();
                        for ev in events {
                            let _ = tx2.try_send(IngestMessage::Tide(ev));
                        }
                    }
                    _ => cb.record_failure(now_sec()),
                }
            }
            tokio::time::sleep(Duration::from_secs(cb.backoff_secs().max(10))).await;
        }
    }));

    // Maritime AIS poller (Digitraffic Marine AIS every 60s)
    let c3 = client.clone();
    let tx3 = tx.clone();
    handles.push(tokio::spawn(async move {
        let mut cb = CircuitBreaker::new(5, 60);
        let lhs = crate::seed_default_lighthouses();
        let url = "https://meri.digitraffic.fi/api/ais/v1/locations";
        loop {
            if cb.allow_request(now_sec()) {
                match crate::fetch_digitraffic_ais(&c3, url, &lhs).await {
                    Ok(drops) if !drops.is_empty() => {
                        cb.record_success();
                        for d in drops {
                            let _ = tx3.try_send(IngestMessage::Maritime(d));
                        }
                    }
                    _ => cb.record_failure(now_sec()),
                }
            }
            tokio::time::sleep(Duration::from_secs(cb.backoff_secs().max(60))).await;
        }
    }));

    // Polite HTTP ping/current monitor for major internet ecosystems (every 45s)
    let c4 = client.clone();
    let tx4 = tx.clone();
    handles.push(tokio::spawn(async move {
        loop {
            for (id, org, url, lat, lon) in crate::seed_default_ping_targets() {
                let pc = crate::probe_http_ping_current(&c4, id, org, url, lat, lon).await;
                let _ = tx4.try_send(IngestMessage::PingCurrent(pc));
            }
            tokio::time::sleep(Duration::from_secs(45)).await;
        }
    }));

    // Bulk NOAA NDBC latest observations poller (every 5 minutes)
    handles.push(spawn_bulk_buoy_poller(
        client.clone(),
        tx.clone(),
        BulkFeedKind::Ndbc,
        "https://www.ndbc.noaa.gov/data/latest_obs/latest_obs.txt",
        300,
        800,
    ));

    // Bulk NOAA CO-OPS water-level stations poller (every 6 minutes)
    handles.push(spawn_bulk_buoy_poller(
        client.clone(),
        tx.clone(),
        BulkFeedKind::Coops,
        "https://api.tidesandcurrents.noaa.gov/mdapi/prod/webapi/stations.json?type=waterlevels",
        360,
        500,
    ));

    // Bulk USGS hourly earthquake feed poller (every 60s)
    handles.push(spawn_bulk_buoy_poller(
        client,
        tx,
        BulkFeedKind::Usgs,
        "https://earthquake.usgs.gov/earthquakes/feed/v1.0/summary/all_hour.geojson",
        60,
        256,
    ));

    handles
}
