use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum DomainError {
    #[error("invalid latitude {0}: expected [-90.0, 90.0]")]
    InvalidLatitude(String),
    #[error("invalid longitude {0}: expected [-180.0, 180.0]")]
    InvalidLongitude(String),
    #[error("invalid zoom {0}: expected [0.0, 30.0]")]
    InvalidZoom(String),
    #[error("invalid two-char fragment: expected digit '0'..'9' followed by alpha 'a'..'f'")]
    InvalidFragment,
    #[error("invalid fish_id: expected 64 lowercase hex characters")]
    InvalidFishId,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ApiErrorBody {
    pub error_code: String,
    pub message: String,
    pub architect_version: String,
    pub request_id: String,
}
