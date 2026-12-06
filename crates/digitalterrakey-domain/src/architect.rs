use serde::{Deserialize, Serialize};

pub const ARCHITECT_VERSION: &str = "ARCHITECT:v1.0.0";
pub const ARCHITECT_DOMAIN_PREFIX: &str = "DIGITALTERRAKEY:ARCH:v1";
pub const PROTOCOL_BINARY_VERSION: u16 = 1;
pub const ARCHITECT_V1_MANIFEST_BYTES: &[u8] = include_bytes!("../../../docs/architect/v1.0.0.md");

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ArchitectVersionManifest {
    pub version: String,
    pub spec_sha256: String,
    pub published_at_ms: i64,
    pub notes: String,
}
