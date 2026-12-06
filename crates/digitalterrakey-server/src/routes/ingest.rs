use crate::routes::{now_ns, now_sec, reserve_ingest_permit, try_send_ingest, HttpError};
use crate::state::{sha256_hex, AppState};
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use digitalterrakey_crypto::compute_tide_event_fragment;
use digitalterrakey_domain::{
    FaceCheckPulse, GeographicAccountEvent, TideEvent, TideSourceKind, TwoCharFragment,
};
use digitalterrakey_ingestors::{FaceCheckRejectReason, IngestMessage};
use serde::Serialize;
use std::sync::Arc;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct IngestAck {
    pub accepted: bool,
    pub extracted_fragment: TwoCharFragment,
}

#[utoipa::path(post, path = "/v1/accounts/events", request_body = GeographicAccountEvent, responses((status = 202, body = IngestAck)))]
pub async fn ingest_account_event(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(input): Json<GeographicAccountEvent>,
) -> Result<(StatusCode, Json<IngestAck>), HttpError> {
    let key = headers
        .get("x-account-key")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| {
            HttpError::new(
                StatusCode::UNAUTHORIZED,
                "INVALID_SIGNATURE",
                "missing x-account-key",
            )
        })?;
    let key_hash = sha256_hex(key);
    let account = state
        .store
        .lock()
        .await
        .find_geographic_account_by_key_hash(&key_hash)
        .map_err(HttpError::db)?
        .ok_or_else(|| {
            HttpError::new(
                StatusCode::UNAUTHORIZED,
                "INVALID_SIGNATURE",
                "unknown geographic account",
            )
        })?;

    let ts = now_ns();
    let combined = format!("{}|{}", input.media_url_or_title, input.payload_digest_hex);
    let fragment = compute_tide_event_fragment(&account.0, combined.as_bytes(), ts);
    try_send_ingest(
        &state.ingest_tx,
        IngestMessage::Tide(TideEvent {
            source_kind: TideSourceKind::GeographicAccount,
            source_id: account.0,
            lat: Some(account.1),
            lon: Some(account.2),
            fetched_at_ns: ts,
            fragment: fragment.clone(),
        }),
    )?;

    Ok((
        StatusCode::ACCEPTED,
        Json(IngestAck {
            accepted: true,
            extracted_fragment: fragment,
        }),
    ))
}

#[utoipa::path(post, path = "/v1/ingest/facecheck/pulse", request_body = FaceCheckPulse, responses((status = 202, body = IngestAck)))]
pub async fn ingest_facecheck_pulse(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    raw_body: Bytes,
) -> Result<(StatusCode, Json<IngestAck>), HttpError> {
    let key_id = headers
        .get("x-facecheck-key-id")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| {
            HttpError::new(
                StatusCode::UNAUTHORIZED,
                "INVALID_SIGNATURE",
                "missing x-facecheck-key-id",
            )
        })?;
    let ts_str = headers
        .get("x-facecheck-timestamp")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| {
            HttpError::new(
                StatusCode::UNAUTHORIZED,
                "INVALID_SIGNATURE",
                "missing x-facecheck-timestamp",
            )
        })?;
    let ts: i64 = ts_str.parse().map_err(|_| {
        HttpError::new(
            StatusCode::UNAUTHORIZED,
            "INVALID_SIGNATURE",
            "invalid timestamp",
        )
    })?;
    let sig = headers
        .get("x-facecheck-signature")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| {
            HttpError::new(
                StatusCode::UNAUTHORIZED,
                "INVALID_SIGNATURE",
                "missing x-facecheck-signature",
            )
        })?;

    let permit = reserve_ingest_permit(&state.ingest_tx)?;

    let bio = state
        .facecheck
        .lock()
        .await
        .verify_and_extract(key_id, ts, sig, &raw_body, now_sec())
        .map_err(|reason| match reason {
            FaceCheckRejectReason::InvalidSignature => HttpError::new(
                StatusCode::UNAUTHORIZED,
                "INVALID_SIGNATURE",
                "invalid FaceCheck HMAC",
            ),
            FaceCheckRejectReason::ReplayDetected => HttpError::new(
                StatusCode::CONFLICT,
                "REPLAY_DETECTED",
                "timestamp expired or duplicate event",
            ),
            FaceCheckRejectReason::PrivacyViolation => HttpError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "PRIVACY_POLICY_VIOLATION",
                "FaceCheck payload must contain only pseudonymized 64-hex fish_id and allowed fields",
            ),
        })?;

    let frag = bio.fragment.clone();
    if let Some(permit) = permit {
        permit.send(IngestMessage::Bio(bio));
    }
    Ok((
        StatusCode::ACCEPTED,
        Json(IngestAck {
            accepted: true,
            extracted_fragment: frag,
        }),
    ))
}
