use crate::routes::ingest::IngestAck;
use crate::routes::{now_ms, require_api_key, try_send_ingest, HttpError};
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use digitalterrakey_crypto::compute_maritime_drop_fragment;
use digitalterrakey_domain::{Lighthouse, LighthouseDropEvent, VesselDockPayload};
use digitalterrakey_ingestors::IngestMessage;
use std::sync::Arc;
use uuid::Uuid;

#[utoipa::path(get, path = "/v1/lighthouses", responses((status = 200, body = Vec<Lighthouse>)))]
pub async fn list_lighthouses(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Lighthouse>>, HttpError> {
    let list = state
        .store
        .lock()
        .await
        .list_lighthouses()
        .map_err(HttpError::db)?;
    Ok(Json(list))
}

#[utoipa::path(
    post,
    path = "/v1/lighthouses/{lighthouse_id}/dock",
    params(("lighthouse_id" = String, Path, description = "Lighthouse identifier")),
    request_body = VesselDockPayload,
    responses((status = 202, body = IngestAck))
)]
pub async fn dock_at_lighthouse(
    State(state): State<Arc<AppState>>,
    Path(lighthouse_id): Path<String>,
    headers: HeaderMap,
    Json(payload): Json<VesselDockPayload>,
) -> Result<(StatusCode, Json<IngestAck>), HttpError> {
    require_api_key(&state, &headers, "invalid or missing x-api-key")?;

    let lh = state
        .store
        .lock()
        .await
        .get_lighthouse(&lighthouse_id)
        .map_err(HttpError::db)?
        .ok_or_else(|| {
            HttpError::new(
                StatusCode::NOT_FOUND,
                "LIGHTHOUSE_NOT_FOUND",
                "unknown lighthouse_id",
            )
        })?;

    let docked_at_ms = payload.docked_at_ms.unwrap_or_else(now_ms);
    let fragment = compute_maritime_drop_fragment(
        &lh.lighthouse_id,
        &lh.port_unlocode,
        payload.drop_kind,
        &payload.vessel_ref,
        &payload.payload_digest_hex,
        docked_at_ms,
    );

    let event = LighthouseDropEvent {
        arrival_id: Uuid::new_v4().to_string(),
        lighthouse_id: lh.lighthouse_id,
        port_unlocode: lh.port_unlocode,
        lat: lh.lat,
        lon: lh.lon,
        vessel_ref: payload.vessel_ref,
        drop_kind: payload.drop_kind,
        customs_ref_hash: payload.customs_ref_hash,
        payload_digest_hex: payload.payload_digest_hex,
        fragment: fragment.clone(),
        docked_at_ms,
    };

    try_send_ingest(&state.ingest_tx, IngestMessage::Maritime(event))?;
    Ok((
        StatusCode::ACCEPTED,
        Json(IngestAck {
            accepted: true,
            extracted_fragment: fragment,
        }),
    ))
}

#[utoipa::path(
    get,
    path = "/v1/lighthouses/{lighthouse_id}/arrivals",
    params(("lighthouse_id" = String, Path, description = "Lighthouse identifier")),
    responses((status = 200, body = Vec<LighthouseDropEvent>))
)]
pub async fn list_lighthouse_arrivals(
    State(state): State<Arc<AppState>>,
    Path(lighthouse_id): Path<String>,
) -> Result<Json<Vec<LighthouseDropEvent>>, HttpError> {
    let list = state
        .store
        .lock()
        .await
        .list_lighthouse_arrivals(&lighthouse_id, 50)
        .map_err(HttpError::db)?;
    Ok(Json(list))
}
