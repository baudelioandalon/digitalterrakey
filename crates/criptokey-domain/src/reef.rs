use crate::TwoCharFragment;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum WaterType {
    Saltwater,
    Freshwater,
    Estuary,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum EcosystemKind {
    CoralReef,
    Atoll,
    AbyssalTrench,
    Shoal,
    PelagicCloud,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum PresenceState {
    PhysicalAndDigital,
    DigitalOnly,
    PhysicalOnly,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct OpportunitySignal {
    pub signal_id: String,
    pub reef_id: String,
    pub category: String,
    pub confidence: f32,
    pub detected_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ReefEcosystem {
    pub reef_id: String,
    pub name: String,
    pub lat: f64,
    pub lon: f64,
    pub depth_m: f64,
    pub water_type: WaterType,
    pub ecosystem_kind: EcosystemKind,
    pub presence_state: PresenceState,
    pub opportunity_signals: Vec<OpportunitySignal>,
    pub updated_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(deny_unknown_fields)]
pub struct ProbedPlaceInput {
    pub place_id: String,
    pub name: String,
    pub lat: f64,
    pub lon: f64,
    #[serde(default)]
    pub has_website: bool,
    #[serde(default)]
    pub has_app: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum ProbeIdentityState {
    AnonymousDigital,
    FacecheckBiometric,
    FacecheckKycVerified,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ProbeScanResponse {
    pub probe_identity_state: ProbeIdentityState,
    pub resolved_fish_id: Option<String>,
    pub places: Vec<SignedPlaceBeacon>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct SignedPlaceBeacon {
    pub place_id: String,
    pub name: String,
    pub lat: f64,
    pub lon: f64,
    pub distance_m: f64,
    pub quadkey: u64,
    pub presence_state: PresenceState,
    pub niche_alert: bool,
    pub architect_version: String,
    pub tick_unix_sec: i64,
    pub place_hash_hex: String,
    pub fragment: TwoCharFragment,
    pub signature_hex: String,
}
