use crate::{DomainError, SecurityTier, TwoCharFragment};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct SpatialPointZoom {
    pub lat: f64,
    pub lon: f64,
    pub zoom: f64,
}

impl SpatialPointZoom {
    pub fn new(lat: f64, lon: f64, zoom: f64) -> Result<Self, DomainError> {
        if !lat.is_finite() || !(-90.0..=90.0).contains(&lat) {
            return Err(DomainError::InvalidLatitude(lat.to_string()));
        }
        if !lon.is_finite() || !(-180.0..=180.0).contains(&lon) {
            return Err(DomainError::InvalidLongitude(lon.to_string()));
        }
        let _ = SecurityTier::from_zoom(zoom)?;
        Ok(Self { lat, lon, zoom })
    }

    pub fn security_tier(&self) -> SecurityTier {
        SecurityTier::from_zoom(self.zoom).expect("validated zoom")
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum BuoySourceKind {
    NoaaNdbc,
    NoaaBuoyCam,
    NoaaCoOps,
    OpenMeteo,
    UsgsSeismic,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct BuoyOrigin {
    pub buoy_id: String,
    pub name: String,
    pub source_kind: BuoySourceKind,
    pub lat: f64,
    pub lon: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct BuoyTelemetry {
    pub buoy_id: String,
    pub observed_at_ms: i64,
    pub wave_height_m: Option<f64>,
    pub dominant_period_s: Option<f64>,
    pub tide_level_m: Option<f64>,
    pub pressure_hpa: Option<f64>,
    pub wind_speed_mps: Option<f64>,
    pub temperature_c: Option<f64>,
    pub raw_payload_bytes: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct BuoyTickState {
    pub buoy_id: String,
    pub name: String,
    pub source_kind: BuoySourceKind,
    pub lat: f64,
    pub lon: f64,
    pub root_hex: String,
    pub current_fragment: TwoCharFragment,
    pub last_observed_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct WaveFront {
    pub wave_id: String,
    pub origin_buoy_id: String,
    pub origin_lat: f64,
    pub origin_lon: f64,
    pub born_tick_unix_sec: i64,
    pub radius_km: f64,
    pub speed_km_per_sec: f64,
    pub bandwidth_km: f64,
    pub seed_fragment: TwoCharFragment,
}
