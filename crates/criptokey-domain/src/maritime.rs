use crate::TwoCharFragment;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum MaritimeDropKind {
    VesselArrival,
    AisPosition,
    CustomsClearance,
    PortManifest,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct Lighthouse {
    pub lighthouse_id: String,
    pub name: String,
    pub port_unlocode: String,
    pub country_code: String,
    pub customs_authority: String,
    pub lat: f64,
    pub lon: f64,
    pub range_km: f64,
    pub last_fragment: TwoCharFragment,
    pub updated_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(deny_unknown_fields)]
pub struct VesselDockPayload {
    pub vessel_ref: String,
    pub drop_kind: MaritimeDropKind,
    #[serde(default)]
    pub customs_ref_hash: Option<String>,
    pub payload_digest_hex: String,
    #[serde(default)]
    pub docked_at_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct LighthouseDropEvent {
    pub arrival_id: String,
    pub lighthouse_id: String,
    pub port_unlocode: String,
    pub lat: f64,
    pub lon: f64,
    pub vessel_ref: String,
    pub drop_kind: MaritimeDropKind,
    pub customs_ref_hash: Option<String>,
    pub payload_digest_hex: String,
    pub fragment: TwoCharFragment,
    pub docked_at_ms: i64,
}
