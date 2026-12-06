use crate::TwoCharFragment;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum KrakenKind {
    HoneypotTrip,
    InternetOutage,
    DdosSpike,
    SimulatedKraken,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum AlertSeverity {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(deny_unknown_fields)]
pub struct HoneypotEventInput {
    pub sensor_id: String,
    pub region_name: String,
    pub lat: f64,
    pub lon: f64,
    pub attack_vector: String,
    #[serde(default)]
    pub source_asn: Option<String>,
    pub payload_digest_hex: String,
    pub severity: AlertSeverity,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(deny_unknown_fields)]
pub struct SimulateKrakenInput {
    pub region_name: String,
    pub lat: f64,
    pub lon: f64,
    #[serde(default = "default_kraken_radius")]
    pub radius_km: f64,
    pub severity: AlertSeverity,
    pub summary: String,
}

fn default_kraken_radius() -> f64 {
    800.0
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct KrakenAlert {
    pub alert_id: String,
    pub kind: KrakenKind,
    pub severity: AlertSeverity,
    pub is_simulation: bool,
    pub region_name: String,
    pub lat: f64,
    pub lon: f64,
    pub radius_km: f64,
    pub summary: String,
    pub fragment: TwoCharFragment,
    pub detected_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct PingCurrent {
    pub target_id: String,
    pub org_group: String,
    pub url: String,
    pub lat: f64,
    pub lon: f64,
    pub is_up: bool,
    pub rtt_ms: f64,
    pub tide_height_index: f64,
    pub current_knots: f64,
    pub fragment: TwoCharFragment,
    pub probed_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct HeatmapCell {
    pub quadkey: u64,
    pub lat: f64,
    pub lon: f64,
    pub active_signals: u64,
    pub intensity: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct TopPlaceInsight {
    pub place_id: String,
    pub name: String,
    pub lat: f64,
    pub lon: f64,
    pub distance_km: f64,
    pub probe_hits: u64,
    pub presence_state: crate::PresenceState,
    pub niche_alert: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct IssuedApiKeyResponse {
    pub key_id: String,
    pub client_name: String,
    pub scopes: Vec<String>,
    pub api_key_once: String,
    pub created_at_ms: i64,
}
