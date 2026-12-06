use crate::routes::{now_ms, require_admin_api_key, HttpError};
use crate::state::{sha256_hex, AppState};
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use criptokey_domain::{
    HeatmapCell, IssuedApiKeyResponse, PingCurrent, PresenceState, TopPlaceInsight,
};
use rand_core::{OsRng, RngCore};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Arc;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct TopPlacesQuery {
    pub lat: f64,
    pub lon: f64,
    #[serde(default = "default_radius_km")]
    pub radius_km: f64,
    #[serde(default = "default_limit")]
    pub limit: usize,
}

fn default_radius_km() -> f64 {
    25.0
}
fn default_limit() -> usize {
    5
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct HeatmapQuery {
    #[serde(default = "default_zoom")]
    pub zoom: f64,
}
fn default_zoom() -> f64 {
    12.0
}

#[derive(Deserialize, ToSchema)]
pub struct IssueApiKeyInput {
    pub client_name: String,
    pub scopes: Vec<String>,
}

async fn check_scoped_key(
    state: &Arc<AppState>,
    headers: &HeaderMap,
    required_scope: &str,
) -> bool {
    let key = headers.get("x-api-key").and_then(|v| v.to_str().ok());
    if state.verify_api_key(key) {
        return true;
    }
    let Some(k) = key else { return false };
    let hashed = sha256_hex(k);
    if let Ok(Some(scopes)) = state.store.lock().await.find_api_key_scopes(&hashed) {
        return scopes.iter().any(|s| s == required_scope || s == "*");
    }
    false
}

#[utoipa::path(get, path = "/v1/ping/currents", responses((status = 200, body = Vec<PingCurrent>)))]
pub async fn list_ping_currents(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<PingCurrent>>, HttpError> {
    let list = state
        .store
        .lock()
        .await
        .list_ping_currents()
        .map_err(HttpError::db)?;
    Ok(Json(list))
}

#[utoipa::path(get, path = "/v1/insights/heatmap", params(HeatmapQuery), responses((status = 200, body = Vec<HeatmapCell>)))]
pub async fn get_heatmap(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<HeatmapQuery>,
) -> Result<Json<Vec<HeatmapCell>>, HttpError> {
    if !check_scoped_key(&state, &headers, "heatmap_insights").await {
        return Err(HttpError::new(
            StatusCode::UNAUTHORIZED,
            "INVALID_SIGNATURE",
            "missing heatmap_insights API key",
        ));
    }
    let reefs = state
        .store
        .lock()
        .await
        .list_reefs(None, None, None)
        .map_err(HttpError::db)?;

    let mut buckets: HashMap<u64, (f64, f64, u64)> = HashMap::new();
    for r in reefs {
        let qk = criptokey_wave::encode_quadkey(r.lat, r.lon, q.zoom.clamp(1.0, 20.0));
        let entry = buckets.entry(qk).or_insert((r.lat, r.lon, 0));
        entry.2 += 1;
    }
    let max_hits = buckets.values().map(|v| v.2).max().unwrap_or(1) as f64;
    let mut cells: Vec<HeatmapCell> = buckets
        .into_iter()
        .map(|(quadkey, (lat, lon, active_signals))| HeatmapCell {
            quadkey,
            lat,
            lon,
            active_signals,
            intensity: (active_signals as f64 / max_hits).clamp(0.0, 1.0),
        })
        .collect();
    cells.sort_by_key(|a| std::cmp::Reverse(a.active_signals));
    Ok(Json(cells))
}

#[utoipa::path(get, path = "/v1/insights/top-places", params(TopPlacesQuery), responses((status = 200, body = Vec<TopPlaceInsight>)))]
pub async fn get_top_places(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<TopPlacesQuery>,
) -> Result<Json<Vec<TopPlaceInsight>>, HttpError> {
    if !check_scoped_key(&state, &headers, "heatmap_insights").await {
        return Err(HttpError::new(
            StatusCode::UNAUTHORIZED,
            "INVALID_SIGNATURE",
            "missing heatmap_insights API key",
        ));
    }
    let reefs = state
        .store
        .lock()
        .await
        .list_reefs(None, None, None)
        .map_err(HttpError::db)?;

    let mut ranked: Vec<TopPlaceInsight> = reefs
        .into_iter()
        .filter_map(|r| {
            let d = criptokey_wave::haversine_km(q.lat, q.lon, r.lat, r.lon);
            if d <= q.radius_km.clamp(0.5, 500.0) {
                Some(TopPlaceInsight {
                    place_id: r.reef_id,
                    name: r.name,
                    lat: r.lat,
                    lon: r.lon,
                    distance_km: d,
                    probe_hits: 1 + r.opportunity_signals.len() as u64,
                    presence_state: r.presence_state,
                    niche_alert: r.presence_state == PresenceState::PhysicalOnly,
                })
            } else {
                None
            }
        })
        .collect();
    ranked.sort_by(|a, b| {
        b.probe_hits
            .cmp(&a.probe_hits)
            .then_with(|| a.distance_km.total_cmp(&b.distance_km))
    });
    ranked.truncate(q.limit.clamp(1, 50));
    Ok(Json(ranked))
}

#[utoipa::path(post, path = "/v1/data/api-keys", request_body = IssueApiKeyInput, responses((status = 201, body = IssuedApiKeyResponse)))]
pub async fn issue_data_api_key(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(input): Json<IssueApiKeyInput>,
) -> Result<(StatusCode, Json<IssuedApiKeyResponse>), HttpError> {
    require_admin_api_key(&state, &headers, "admin x-api-key required")?;
    let mut raw = [0u8; 24];
    OsRng.fill_bytes(&mut raw);
    let api_key_once = format!("ck_live_{}", hex::encode(raw));
    let key_sha = sha256_hex(&api_key_once);
    let key_id = Uuid::new_v4().to_string();
    let created = now_ms();
    state
        .store
        .lock()
        .await
        .insert_api_key_hash(&key_id, &input.client_name, &key_sha, &input.scopes, created)
        .map_err(HttpError::db)?;
    Ok((
        StatusCode::CREATED,
        Json(IssuedApiKeyResponse {
            key_id,
            client_name: input.client_name,
            scopes: input.scopes,
            api_key_once,
            created_at_ms: created,
        }),
    ))
}
