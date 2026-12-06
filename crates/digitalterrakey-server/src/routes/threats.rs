use crate::routes::{
    now_ms, require_api_key, require_scoped_api_key, reserve_ingest_permit, HttpError,
};
use crate::state::AppState;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use digitalterrakey_crypto::compute_kraken_alert_fragment;
use digitalterrakey_domain::{
    AlertSeverity, HoneypotEventInput, KrakenAlert, KrakenKind, SimulateKrakenInput,
    SpatialPointZoom,
};
use digitalterrakey_ingestors::IngestMessage;
use serde::Deserialize;
use std::sync::Arc;
use utoipa::IntoParams;
use uuid::Uuid;

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ThreatAlertsQuery {
    pub severity: Option<AlertSeverity>,
    #[serde(default = "default_true")]
    pub include_simulations: bool,
}

fn default_true() -> bool {
    true
}

async fn persist_and_publish_alert(
    state: &Arc<AppState>,
    alert: KrakenAlert,
) -> Result<(StatusCode, Json<KrakenAlert>), HttpError> {
    let permit = reserve_ingest_permit(&state.ingest_tx)?;
    state
        .store
        .lock()
        .await
        .record_kraken_alert(&alert)
        .map_err(HttpError::db)?;
    if let Some(permit) = permit {
        permit.send(IngestMessage::Kraken(alert.clone()));
    }
    Ok((StatusCode::ACCEPTED, Json(alert)))
}

#[utoipa::path(post, path = "/v1/threat/honeypot", request_body = HoneypotEventInput, responses((status = 202, body = KrakenAlert)))]
pub async fn ingest_honeypot(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(input): Json<HoneypotEventInput>,
) -> Result<(StatusCode, Json<KrakenAlert>), HttpError> {
    require_scoped_api_key(
        &state,
        &headers,
        "honeypot_alerts",
        "invalid or missing x-api-key",
    )
    .await?;
    let _ = SpatialPointZoom::new(input.lat, input.lon, 10.0)
        .map_err(|e| HttpError::new(StatusCode::BAD_REQUEST, "INVALID_COORDINATES", e.to_string()))?;

    let alert_id = format!("hp-{}", Uuid::new_v4());
    let detected_at_ms = now_ms();
    let fragment = compute_kraken_alert_fragment(
        &alert_id,
        KrakenKind::HoneypotTrip,
        &input.region_name,
        &input.payload_digest_hex,
        detected_at_ms,
    );
    let summary = format!(
        "Honeypot {} triggered ({}) asn={}",
        input.sensor_id,
        input.attack_vector,
        input.source_asn.as_deref().unwrap_or("unknown")
    );
    let alert = KrakenAlert {
        alert_id,
        kind: KrakenKind::HoneypotTrip,
        severity: input.severity,
        is_simulation: false,
        region_name: input.region_name,
        lat: input.lat,
        lon: input.lon,
        radius_km: 150.0,
        summary,
        fragment,
        detected_at_ms,
    };
    persist_and_publish_alert(&state, alert).await
}

#[utoipa::path(post, path = "/v1/threat/kraken/simulate", request_body = SimulateKrakenInput, responses((status = 202, body = KrakenAlert)))]
pub async fn simulate_kraken(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(input): Json<SimulateKrakenInput>,
) -> Result<(StatusCode, Json<KrakenAlert>), HttpError> {
    require_api_key(&state, &headers, "invalid or missing x-api-key")?;
    let _ = SpatialPointZoom::new(input.lat, input.lon, 5.0)
        .map_err(|e| HttpError::new(StatusCode::BAD_REQUEST, "INVALID_COORDINATES", e.to_string()))?;

    let alert_id = format!("sim-kraken-{}", Uuid::new_v4());
    let detected_at_ms = now_ms();
    let fragment = compute_kraken_alert_fragment(
        &alert_id,
        KrakenKind::SimulatedKraken,
        &input.region_name,
        &input.summary,
        detected_at_ms,
    );
    let alert = KrakenAlert {
        alert_id,
        kind: KrakenKind::SimulatedKraken,
        severity: input.severity,
        is_simulation: true,
        region_name: input.region_name,
        lat: input.lat,
        lon: input.lon,
        radius_km: input.radius_km.clamp(10.0, 10_000.0),
        summary: input.summary,
        fragment,
        detected_at_ms,
    };
    persist_and_publish_alert(&state, alert).await
}

#[utoipa::path(get, path = "/v1/threat/alerts", params(ThreatAlertsQuery), responses((status = 200, body = Vec<KrakenAlert>)))]
pub async fn list_threat_alerts(
    State(state): State<Arc<AppState>>,
    Query(q): Query<ThreatAlertsQuery>,
) -> Result<Json<Vec<KrakenAlert>>, HttpError> {
    let alerts = state
        .store
        .lock()
        .await
        .list_kraken_alerts(q.severity, q.include_simulations)
        .map_err(HttpError::db)?;
    Ok(Json(alerts))
}
