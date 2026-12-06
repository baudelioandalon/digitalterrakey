use crate::routes::{now_sec, parse_commitment_hex, HttpError};
use crate::state::{AppState, ForgeSession};
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use digitalterrakey_crypto::{derive_key_material, extract_two_char_from_digest, KeyDerivationRequest};
use digitalterrakey_domain::{
    DerivedKeyEnvelope, EntropyHealth, KeyFormat, SecurityTier, SpatialPointZoom, TwoCharFragment,
};
use rand_core::{OsRng, RngCore};
use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};
use std::sync::Arc;
use subtle::ConstantTimeEq;
use utoipa::ToSchema;
use uuid::Uuid;

pub const MAX_FORGE_SESSIONS: usize = 1024;
pub const MAX_FORGE_PICKS: usize = 64;

#[derive(Serialize, ToSchema)]
pub struct CreateForgeSessionResponse {
    pub session_id: String,
    pub session_token: String,
    pub expires_at_sec: i64,
}

#[derive(Deserialize, ToSchema)]
pub struct ForgePickInput {
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub zoom: Option<f64>,
    pub buoy_id: Option<String>,
    pub client_commitment_hex: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct ForgePickResponse {
    pub captured_fragment: TwoCharFragment,
    pub total_picks: usize,
    pub max_security_tier: SecurityTier,
}

#[derive(Deserialize, ToSchema)]
pub struct FinalizeForgeInput {
    pub format: KeyFormat,
    #[serde(default)]
    pub derivation_path: Option<String>,
    #[serde(default)]
    pub require_healthy: bool,
}

fn extract_forge_token(headers: &HeaderMap) -> Result<&str, HttpError> {
    headers
        .get("x-forge-token")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| {
            HttpError::new(
                StatusCode::UNAUTHORIZED,
                "INVALID_SIGNATURE",
                "missing x-forge-token",
            )
        })
}

fn verify_active_session<'a>(
    sessions: &'a mut std::collections::HashMap<String, ForgeSession>,
    id: &str,
    token: &str,
    missing_as_unauthorized: bool,
) -> Result<&'a mut ForgeSession, HttpError> {
    let valid = match sessions.get(id) {
        Some(sess) => bool::from(sess.session_token.as_bytes().ct_eq(token.as_bytes())),
        None => {
            return Err(if missing_as_unauthorized {
                HttpError::new(
                    StatusCode::UNAUTHORIZED,
                    "INVALID_SIGNATURE",
                    "invalid session or token",
                )
            } else {
                HttpError::new(
                    StatusCode::NOT_FOUND,
                    "SESSION_NOT_FOUND",
                    "forge session not found",
                )
            });
        }
    };
    if !valid {
        return Err(HttpError::new(
            StatusCode::UNAUTHORIZED,
            "INVALID_SIGNATURE",
            if missing_as_unauthorized {
                "invalid session or token"
            } else {
                "invalid forge token"
            },
        ));
    }
    if sessions[id].expires_at_sec < now_sec() {
        sessions.remove(id);
        return Err(HttpError::new(
            StatusCode::UNAUTHORIZED,
            "SESSION_EXPIRED",
            "forge session expired",
        ));
    }
    Ok(sessions.get_mut(id).expect("verified session exists"))
}

#[utoipa::path(post, path = "/v1/forge/session", responses((status = 201, body = CreateForgeSessionResponse)))]
pub async fn create_session(
    State(state): State<Arc<AppState>>,
) -> Result<(StatusCode, Json<CreateForgeSessionResponse>), HttpError> {
    let now = now_sec();
    let session_id = Uuid::new_v4().to_string();
    let mut tok_bytes = [0u8; 24];
    OsRng.fill_bytes(&mut tok_bytes);
    let session_token = hex::encode(tok_bytes);
    let expires_at_sec = now + 120;

    {
        let mut sessions = state.forge_sessions.lock().await;
        sessions.retain(|_, s| s.expires_at_sec >= now);
        if sessions.len() >= MAX_FORGE_SESSIONS {
            return Err(HttpError::new(
                StatusCode::TOO_MANY_REQUESTS,
                "RATE_LIMITED",
                "too many active forge sessions; retry later",
            ));
        }
        sessions.insert(
            session_id.clone(),
            ForgeSession {
                session_token: session_token.clone(),
                expires_at_sec,
                picks: Vec::new(),
                max_tier: SecurityTier::T1Orbit,
                last_point: None,
                client_commitments: Vec::new(),
            },
        );
    }

    Ok((
        StatusCode::CREATED,
        Json(CreateForgeSessionResponse {
            session_id,
            session_token,
            expires_at_sec,
        }),
    ))
}

#[utoipa::path(
    post,
    path = "/v1/forge/{id}/pick",
    params(("id" = String, Path, description = "Forge session ID")),
    request_body = ForgePickInput,
    responses((status = 200, body = ForgePickResponse))
)]
pub async fn pick_digit(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(input): Json<ForgePickInput>,
) -> Result<Json<ForgePickResponse>, HttpError> {
    let token = extract_forge_token(&headers)?;

    // Authenticate session, verify expiry, and enforce per-session pick cap before touching wave state
    {
        let mut sessions = state.forge_sessions.lock().await;
        let sess = verify_active_session(&mut sessions, &id, token, false)?;
        if sess.picks.len() >= MAX_FORGE_PICKS || sess.client_commitments.len() >= MAX_FORGE_PICKS {
            return Err(HttpError::new(
                StatusCode::TOO_MANY_REQUESTS,
                "RATE_LIMITED",
                "maximum picks per forge session reached",
            ));
        }
    }

    let point = if let (Some(lat), Some(lon), Some(zoom)) = (input.lat, input.lon, input.zoom) {
        Some(SpatialPointZoom::new(lat, lon, zoom).map_err(|e| {
            HttpError::new(
                StatusCode::BAD_REQUEST,
                "INVALID_COORDINATES",
                e.to_string(),
            )
        })?)
    } else {
        None
    };

    let commitment = parse_commitment_hex(input.client_commitment_hex.as_deref())?;

    if input.buoy_id.is_none() && point.is_none() {
        return Err(HttpError::new(
            StatusCode::BAD_REQUEST,
            "INVALID_COORDINATES",
            "provide either (lat, lon, zoom) or buoy_id",
        ));
    }

    let captured = {
        let wave = state.wave.lock().await;
        if let Some(ref buoy_id) = input.buoy_id {
            wave.buoy_fragment(buoy_id).ok_or_else(|| {
                HttpError::new(StatusCode::NOT_FOUND, "BUOY_NOT_FOUND", "unknown buoy_id")
            })?
        } else if let Some(pt) = point {
            let (_, wf) = wave.sample_field(pt);
            let digest: [u8; 32] = Sha3_256::digest(wf).into();
            extract_two_char_from_digest(&digest)
        } else {
            unreachable!("checked buoy_id or point is present")
        }
    };

    let mut sessions = state.forge_sessions.lock().await;
    let sess = verify_active_session(&mut sessions, &id, token, false)?;
    if sess.picks.len() >= MAX_FORGE_PICKS || sess.client_commitments.len() >= MAX_FORGE_PICKS {
        return Err(HttpError::new(
            StatusCode::TOO_MANY_REQUESTS,
            "RATE_LIMITED",
            "maximum picks per forge session reached",
        ));
    }

    sess.picks.push(captured.clone());
    if let Some(pt) = point {
        let tier = pt.security_tier();
        if tier > sess.max_tier {
            sess.max_tier = tier;
        }
        sess.last_point = Some(pt);
    }
    if let Some(c) = commitment {
        sess.client_commitments.push(c);
    }

    Ok(Json(ForgePickResponse {
        captured_fragment: captured,
        total_picks: sess.picks.len(),
        max_security_tier: sess.max_tier,
    }))
}

#[utoipa::path(
    post,
    path = "/v1/forge/{id}/finalize",
    params(("id" = String, Path, description = "Forge session ID")),
    request_body = FinalizeForgeInput,
    responses((status = 200, body = DerivedKeyEnvelope))
)]
pub async fn finalize_session(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(input): Json<FinalizeForgeInput>,
) -> Result<Json<DerivedKeyEnvelope>, HttpError> {
    let token = extract_forge_token(&headers)?;

    let point = {
        let mut sessions = state.forge_sessions.lock().await;
        let sess = verify_active_session(&mut sessions, &id, token, true)?;
        sess.last_point
            .unwrap_or_else(|| SpatialPointZoom::new(0.0, 0.0, 10.0).expect("valid default"))
    };

    let (health, quadkey, wave_vec) = {
        let wave = state.wave.lock().await;
        let h = wave.current_health();
        if h == EntropyHealth::Halted || (input.require_healthy && h != EntropyHealth::Healthy) {
            return Err(HttpError::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "ENTROPY_HALTED",
                "entropy source health insufficient for private key derivation",
            ));
        }
        let (qk, wf) = wave.sample_field(point);
        (h, qk, wf)
    };

    let sess = {
        let mut sessions = state.forge_sessions.lock().await;
        let _ = verify_active_session(&mut sessions, &id, token, true)?;
        sessions.remove(&id).expect("verified session exists")
    };

    let client_entropy = if sess.client_commitments.is_empty() {
        None
    } else {
        let mut h = blake3::Hasher::new();
        for c in &sess.client_commitments {
            h.update(c);
        }
        Some(*h.finalize().as_bytes())
    };

    let pulse_hash = *state.last_pulse_hash.lock().await;
    let tick = *state.last_tick.lock().await;

    let env = derive_key_material(
        KeyDerivationRequest {
            security_tier: sess.max_tier,
            format: input.format,
            tick_unix_sec: tick,
            pulse_hash,
            quadkey,
            wave_field_vector: wave_vec,
            interactive_picks: &sess.picks,
            client_entropy,
            derivation_path: input.derivation_path.as_deref(),
            health_status: health,
        },
        &mut OsRng,
    )
    .map_err(|e| HttpError::new(StatusCode::BAD_REQUEST, "DERIVATION_ERROR", e.to_string()))?;

    // `sess` drops here and triggers ZeroizeOnDrop automatically
    Ok(Json(env))
}
