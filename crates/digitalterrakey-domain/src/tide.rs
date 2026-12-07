use crate::{DomainError, TwoCharFragment};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum TideSourceKind {
    Gdelt,
    WikimediaSse,
    RssAtom,
    GeographicAccount,
    PlayerProbe,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct TideEvent {
    pub source_kind: TideSourceKind,
    pub source_id: String,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub fetched_at_ns: u64,
    pub fragment: TwoCharFragment,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum FaceCheckEventKind {
    Birth,
    Heartbeat,
    Consume,
    PulseEnd,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum FishWinReason {
    MasterPrecedence,
    AgePrecedence,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum FishDietWindow {
    Hour,
    Day,
    Week,
    Month,
}

impl FishDietWindow {
    pub fn duration_ms(self) -> i64 {
        match self {
            Self::Hour => 3_600_000,
            Self::Day => 86_400_000,
            Self::Week => 7 * 86_400_000,
            Self::Month => 30 * 86_400_000,
        }
    }
}

/// Resolves which fish absorbs the other when two duplicate enrollments meet:
/// 1) Master enrollment (`is_master = true`) ALWAYS wins even if younger.
/// 2) Otherwise oldest age (smallest `born_at_ms`) prevails.
/// 3) Tie-breaker: lexicographically smaller `fish_id`.
pub fn resolve_fish_winner<'a>(
    a: (&'a str, bool, i64),
    b: (&'a str, bool, i64),
) -> (&'a str, &'a str, FishWinReason) {
    match (a.1, b.1) {
        (true, false) => (a.0, b.0, FishWinReason::MasterPrecedence),
        (false, true) => (b.0, a.0, FishWinReason::MasterPrecedence),
        _ => {
            if a.2 < b.2 || (a.2 == b.2 && a.0 <= b.0) {
                (a.0, b.0, FishWinReason::AgePrecedence)
            } else {
                (b.0, a.0, FishWinReason::AgePrecedence)
            }
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(deny_unknown_fields)]
pub struct CoarseRegion {
    pub lat: f64,
    pub lon: f64,
    pub precision_km: f64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum IdentityTier {
    #[default]
    Unverified,
    BiometricOnly,
    KycIdVerified,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(deny_unknown_fields)]
pub struct FaceCheckPulse {
    pub fish_id: String,
    pub event_kind: FaceCheckEventKind,
    #[serde(default)]
    pub identity_tier: IdentityTier,
    #[serde(default)]
    pub is_master: bool,
    #[serde(default)]
    pub consumed_fish_id: Option<String>,
    #[serde(default)]
    pub peer_is_master: Option<bool>,
    #[serde(default)]
    pub peer_born_at_ms: Option<i64>,
    pub event_hash: String,
    #[serde(default)]
    pub coarse_region: Option<CoarseRegion>,
    pub occurred_at_ms: i64,
}

impl FaceCheckPulse {
    fn is_valid_hex64(s: &str) -> bool {
        s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    }

    pub fn validate_privacy(&self) -> Result<(), DomainError> {
        if !Self::is_valid_hex64(&self.fish_id) {
            return Err(DomainError::InvalidFishId);
        }
        if let Some(ref peer) = self.consumed_fish_id {
            if !Self::is_valid_hex64(peer) {
                return Err(DomainError::InvalidFishId);
            }
        }
        if self.event_kind == FaceCheckEventKind::Consume && self.consumed_fish_id.is_none() {
            return Err(DomainError::InvalidFishId);
        }
        if let Some(region) = self.coarse_region {
            if !region.lat.is_finite() || !(-90.0..=90.0).contains(&region.lat) {
                return Err(DomainError::InvalidLatitude(region.lat.to_string()));
            }
            if !region.lon.is_finite() || !(-180.0..=180.0).contains(&region.lon) {
                return Err(DomainError::InvalidLongitude(region.lon.to_string()));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct BioPulseTickEvent {
    pub fish_id: String,
    pub event_kind: FaceCheckEventKind,
    pub identity_tier: IdentityTier,
    pub is_master: bool,
    pub consumed_fish_id: Option<String>,
    pub peer_is_master: Option<bool>,
    pub peer_born_at_ms: Option<i64>,
    pub fragment: TwoCharFragment,
    pub coarse_region: Option<CoarseRegion>,
    pub occurred_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ConsumedFishRecord {
    pub consumption_id: String,
    pub winner_fish_id: String,
    pub consumed_fish_id: String,
    pub win_reason: FishWinReason,
    pub tick_unix_sec: i64,
    pub pulse_hash: String,
    pub consumed_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct FishDietSummary {
    pub window: FishDietWindow,
    pub from_ms: i64,
    pub to_ms: i64,
    pub total_verifications: usize,
    pub verifications: Vec<BioSnapshotReceipt>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct FishProfile {
    pub fish_id: String,
    pub resolved_from_fish_id: Option<String>,
    pub is_master: bool,
    pub identity_tier: IdentityTier,
    pub born_at_ms: i64,
    pub consumed_fish: Vec<ConsumedFishRecord>,
    pub diet: FishDietSummary,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct BioSnapshotReceipt {
    pub receipt_id: String,
    pub fish_id: String,
    pub event_kind: FaceCheckEventKind,
    pub identity_tier: IdentityTier,
    pub extracted_fragment: TwoCharFragment,
    pub tick_unix_sec: i64,
    pub pulse_hash: String,
    pub occurred_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct BasinPulseInput {
    pub basin_id: String,
    pub display_name: String,
    pub kind: crate::WaterBodyKind,
    pub expected_hz: f64,
    #[serde(default)]
    pub approx_city: Option<String>,
    #[serde(default)]
    pub approx_country: Option<String>,
    #[serde(default)]
    pub approx_lat: Option<f64>,
    #[serde(default)]
    pub approx_lon: Option<f64>,
    pub leaf_digest: [u8; 32],
    pub fragment: TwoCharFragment,
    pub occurred_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct GeographicAccountEvent {
    pub media_url_or_title: String,
    pub payload_digest_hex: String,
}
