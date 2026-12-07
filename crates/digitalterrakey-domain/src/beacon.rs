use crate::{
    BasinTickState, BioPulseTickEvent, BuoyTickState, EntropyHealth, KrakenAlert,
    LighthouseDropEvent, WaveFront,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct PublicPulse {
    pub architect_version: String,
    pub spec_sha256: String,
    pub tick_unix_sec: i64,
    pub prev_pulse_hash: String,
    pub buoys_merkle_root: String,
    pub tide_batch_hash: String,
    pub pulse_hash: String,
    pub canonical_bytes_hex: String,
    pub signature_hex: String,
    pub health_status: EntropyHealth,
    pub tide_count: u32,
    pub bio_count: u32,
    pub maritime_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct MerkleProofStep {
    pub sibling_hex: String,
    pub is_left: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct MerkleInclusionProof {
    pub tick_unix_sec: i64,
    pub buoy_id: String,
    pub leaf_hex: String,
    pub root_hex: String,
    pub steps: Vec<MerkleProofStep>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct StreamTickMessage {
    pub pulse: PublicPulse,
    pub buoys: Vec<BuoyTickState>,
    pub active_waves: Vec<WaveFront>,
    pub bio_events: Vec<BioPulseTickEvent>,
    pub maritime_events: Vec<LighthouseDropEvent>,
    pub kraken_alerts: Vec<KrakenAlert>,
    #[serde(default)]
    pub basins: Vec<BasinTickState>,
    #[serde(default)]
    pub basins_merkle_root: String,
}
