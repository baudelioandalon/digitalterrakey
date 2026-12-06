use crate::routes::{parse_commitment_hex, require_scoped_api_key, HttpError};
use crate::state::AppState;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use digitalterrakey_crypto::{derive_key_material, KeyDerivationRequest};
use digitalterrakey_domain::{DerivedKeyEnvelope, EntropyHealth, KeyFormat, SpatialPointZoom};
use rand_core::OsRng;
use serde::Deserialize;
use std::sync::Arc;
use utoipa::ToSchema;

#[derive(Deserialize, ToSchema)]
pub struct DeriveKeyInput {
    pub lat: f64,
    pub lon: f64,
    pub zoom: f64,
    pub format: KeyFormat,
    #[serde(default)]
    pub derivation_path: Option<String>,
    #[serde(default)]
    pub client_commitment_hex: Option<String>,
    #[serde(default)]
    pub require_healthy: bool,
}

#[utoipa::path(post, path = "/v1/keys/derive", request_body = DeriveKeyInput, responses((status = 200, body = DerivedKeyEnvelope)))]
pub async fn derive_key(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(input): Json<DeriveKeyInput>,
) -> Result<Json<DerivedKeyEnvelope>, HttpError> {
    if !state.config.allow_anonymous_derive {
        require_scoped_api_key(&state, &headers, "keys", "invalid or missing x-api-key").await?;
    }

    let point = SpatialPointZoom::new(input.lat, input.lon, input.zoom)
        .map_err(|e| HttpError::new(StatusCode::BAD_REQUEST, "INVALID_COORDINATES", e.to_string()))?;

    let client_entropy = parse_commitment_hex(input.client_commitment_hex.as_deref())?;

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

    let pulse_hash = *state.last_pulse_hash.lock().await;
    let tick = *state.last_tick.lock().await;

    let env = derive_key_material(
        KeyDerivationRequest {
            security_tier: point.security_tier(),
            format: input.format,
            tick_unix_sec: tick,
            pulse_hash,
            quadkey,
            wave_field_vector: wave_vec,
            interactive_picks: &[],
            client_entropy,
            derivation_path: input.derivation_path.as_deref(),
            health_status: health,
        },
        &mut OsRng,
    )
    .map_err(|e| HttpError::new(StatusCode::BAD_REQUEST, "DERIVATION_ERROR", e.to_string()))?;

    Ok(Json(env))
}
