use crate::{BuoyOrigin, EntropyHealth, Lighthouse, PublicPulse, TwoCharFragment, WaterType};
use serde::{Deserialize, Serialize};

pub const DTK_CATALOG_VERSION: &str = "DTK_CATALOG:v1.0.0";
pub const DTK_STREAM_SCHEMA_VERSION: &str = "DTK_STREAM:v1.0.0";
pub const DEFAULT_WORLD_ID: &str = "DTK-W01";
pub const DTK_STREAM_TOKEN_PREFIX: &str = "dtk_stream_";
pub const DTK_LIVE_TOKEN_PREFIX: &str = "dtk_live_";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct WorldGenesis {
    pub world_id: String,
    pub architect_version: String,
    pub catalog_version: String,
    pub spec_sha256: String,
    pub genesis_unix_sec: i64,
    pub beacon_pubkey_hex: String,
}

impl WorldGenesis {
    pub fn elapsed_since_genesis(&self, tick_unix_sec: i64) -> u64 {
        tick_unix_sec.saturating_sub(self.genesis_unix_sec).max(0) as u64
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum WaterBodyKind {
    River,
    Lake,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum FishPulseState {
    Active,
    Fading,
    Flatline,
}

impl FishPulseState {
    pub fn from_idle_secs(
        idle_secs: i64,
        fading_after_secs: i64,
        flatline_after_secs: i64,
    ) -> Self {
        if idle_secs >= flatline_after_secs {
            Self::Flatline
        } else if idle_secs >= fading_after_secs {
            Self::Fading
        } else {
            Self::Active
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct FishSpeciesSpec {
    pub species_id: String,
    pub display_name: String,
    pub color_hex: String,
    pub is_master_tier: bool,
    pub requires_kyc: bool,
    pub base_speed: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct FishSchoolSpec {
    pub school_id: String,
    pub region_name: String,
    pub water_type: WaterType,
    pub center_lat: f64,
    pub center_lon: f64,
    pub radius_km: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct EcosystemTaxonomy {
    pub ecosystem_id: String,
    pub name: String,
    pub water_type: WaterType,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct StreamBasinSpec {
    pub basin_id: String,
    pub display_name: String,
    pub kind: WaterBodyKind,
    pub expected_hz: f64,
    pub approx_lat: Option<f64>,
    pub approx_lon: Option<f64>,
    pub approx_country: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct SensorCatalogEntry {
    pub sensor_id: String,
    pub sensor_kind: String,
    pub label: String,
    pub lat: f64,
    pub lon: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct CatalogPayload {
    pub catalog_version: String,
    pub schema_migration_version: u32,
    pub genesis: WorldGenesis,
    pub buoys: Vec<BuoyOrigin>,
    pub lighthouses: Vec<Lighthouse>,
    pub fish_species: Vec<FishSpeciesSpec>,
    pub fish_schools: Vec<FishSchoolSpec>,
    pub ecosystems: Vec<EcosystemTaxonomy>,
    pub basins: Vec<StreamBasinSpec>,
    pub sensors: Vec<SensorCatalogEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct SignedCatalogManifest {
    pub catalog_cid_blake3: String,
    pub signature_hex: String,
    pub payload: CatalogPayload,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct TravelingFragmentDelta {
    pub source_kind: String,
    pub source_id: String,
    pub lat: f64,
    pub lon: f64,
    pub fragment: TwoCharFragment,
    pub observed_hz: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct BasinTickState {
    pub basin_id: String,
    pub display_name: String,
    pub kind: WaterBodyKind,
    pub approx_city: Option<String>,
    pub approx_country: Option<String>,
    pub approx_lat: Option<f64>,
    pub approx_lon: Option<f64>,
    pub observed_hz: f64,
    pub expected_hz: f64,
    pub current_fragment: TwoCharFragment,
    pub leaf_hash_hex: String,
    pub last_event_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(deny_unknown_fields)]
pub struct BasinRegistrationRequest {
    pub basin_id: String,
    pub display_name: String,
    pub kind: WaterBodyKind,
    pub expected_hz: f64,
    #[serde(default)]
    pub approx_city: Option<String>,
    #[serde(default)]
    pub approx_country: Option<String>,
    #[serde(default)]
    pub approx_lat: Option<f64>,
    #[serde(default)]
    pub approx_lon: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct StatelessTokenClaims {
    pub key_id: String,
    pub client_name: String,
    pub basin_id: Option<String>,
    pub scopes: Vec<String>,
    pub issued_at_sec: i64,
    pub expires_at_sec: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct BasinRegistrationResult {
    pub basin: StreamBasinSpec,
    pub stream_token: String,
    pub key_id: String,
    pub beacon_pubkey_hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct SignedBioSnapshotReceipt {
    pub receipt: crate::BioSnapshotReceipt,
    pub beacon_pubkey_hex: String,
    pub receipt_hash_hex: String,
    pub signature_hex: String,
}

fn default_ecg_amplitude() -> f64 {
    1.0
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ActiveFishDelta {
    pub fish_id_short: String,
    pub species_id: String,
    pub school_id: String,
    pub is_master: bool,
    pub kyc_id_verified: bool,
    pub pulse_state: FishPulseState,
    pub lat: f64,
    pub lon: f64,
    pub last_fragment: TwoCharFragment,
    pub last_heartbeat_sec: i64,
    #[serde(default)]
    pub birth_existence_seq: u64,
    #[serde(default = "default_ecg_amplitude")]
    pub ecg_amplitude: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct StreamDeltaPayload {
    pub active_buoys_count: usize,
    pub active_basins_count: usize,
    pub active_fish_count: usize,
    pub traveling_fragments: Vec<TravelingFragmentDelta>,
    pub active_school_delta: Vec<ActiveFishDelta>,
    #[serde(default)]
    pub basins_merkle_root: String,
    #[serde(default)]
    pub active_basins: Vec<BasinTickState>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct StreamDeltaEnvelope {
    pub stream_schema: String,
    pub world_id: String,
    pub genesis_unix_sec: i64,
    pub existence_seq: u64,
    pub elapsed_since_genesis_sec: u64,
    pub health_status: EntropyHealth,
    pub pulse: PublicPulse,
    pub delta: StreamDeltaPayload,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_genesis_computes_non_negative_elapsed_seconds() {
        let g = WorldGenesis {
            world_id: DEFAULT_WORLD_ID.to_string(),
            architect_version: crate::ARCHITECT_VERSION.to_string(),
            catalog_version: DTK_CATALOG_VERSION.to_string(),
            spec_sha256: "a".repeat(64),
            genesis_unix_sec: 1_796_600_000,
            beacon_pubkey_hex: "b".repeat(64),
        };
        assert_eq!(g.elapsed_since_genesis(1_796_600_000), 0);
        assert_eq!(g.elapsed_since_genesis(1_796_603_661), 3_661);
        assert_eq!(g.elapsed_since_genesis(1_796_500_000), 0);
    }

    #[test]
    fn fish_pulse_state_transitions_active_fading_flatline() {
        assert_eq!(
            FishPulseState::from_idle_secs(0, 100, 300),
            FishPulseState::Active
        );
        assert_eq!(
            FishPulseState::from_idle_secs(99, 100, 300),
            FishPulseState::Active
        );
        assert_eq!(
            FishPulseState::from_idle_secs(100, 100, 300),
            FishPulseState::Fading
        );
        assert_eq!(
            FishPulseState::from_idle_secs(299, 100, 300),
            FishPulseState::Fading
        );
        assert_eq!(
            FishPulseState::from_idle_secs(300, 100, 300),
            FishPulseState::Flatline
        );
    }

    #[test]
    fn signed_catalog_manifest_roundtrips_json_with_snake_case_enums() {
        let frag = TwoCharFragment::new('4', 'c').unwrap();
        let manifest = SignedCatalogManifest {
            catalog_cid_blake3: "c".repeat(64),
            signature_hex: "d".repeat(128),
            payload: CatalogPayload {
                catalog_version: DTK_CATALOG_VERSION.to_string(),
                schema_migration_version: 1,
                genesis: WorldGenesis {
                    world_id: DEFAULT_WORLD_ID.to_string(),
                    architect_version: crate::ARCHITECT_VERSION.to_string(),
                    catalog_version: DTK_CATALOG_VERSION.to_string(),
                    spec_sha256: "a".repeat(64),
                    genesis_unix_sec: 1_796_600_000,
                    beacon_pubkey_hex: "b".repeat(64),
                },
                buoys: vec![BuoyOrigin {
                    buoy_id: "41046".to_string(),
                    name: "East Bahamas".to_string(),
                    source_kind: crate::BuoySourceKind::NoaaNdbc,
                    lat: 23.822,
                    lon: -68.384,
                }],
                lighthouses: vec![Lighthouse {
                    lighthouse_id: "LH-01".to_string(),
                    name: "Veracruz".to_string(),
                    port_unlocode: "MXVER".to_string(),
                    country_code: "MX".to_string(),
                    customs_authority: "ANAM".to_string(),
                    lat: 19.20,
                    lon: -96.13,
                    range_km: 45.0,
                    last_fragment: frag,
                    updated_at_ms: 1_796_600_000_000,
                }],
                fish_species: vec![FishSpeciesSpec {
                    species_id: "koi_master".to_string(),
                    display_name: "Master Koi".to_string(),
                    color_hex: "#FFB703".to_string(),
                    is_master_tier: true,
                    requires_kyc: true,
                    base_speed: 1.5,
                }],
                fish_schools: vec![FishSchoolSpec {
                    school_id: "atlantic_north".to_string(),
                    region_name: "North Atlantic".to_string(),
                    water_type: WaterType::Saltwater,
                    center_lat: 35.0,
                    center_lon: -40.0,
                    radius_km: 1200.0,
                }],
                ecosystems: vec![EcosystemTaxonomy {
                    ecosystem_id: "coral_01".to_string(),
                    name: "Barrier Reef".to_string(),
                    water_type: WaterType::Saltwater,
                    description: "Tropical reef basin".to_string(),
                }],
                basins: vec![StreamBasinSpec {
                    basin_id: "river_amazon".to_string(),
                    display_name: "Amazon River".to_string(),
                    kind: WaterBodyKind::River,
                    expected_hz: 1.25,
                    approx_lat: Some(-3.1),
                    approx_lon: Some(-60.0),
                    approx_country: Some("BR".to_string()),
                }],
                sensors: vec![SensorCatalogEntry {
                    sensor_id: "sens-01".to_string(),
                    sensor_kind: "tide_gauge".to_string(),
                    label: "Gauge 01".to_string(),
                    lat: 20.6,
                    lon: -105.2,
                }],
            },
        };

        let json = serde_json::to_string(&manifest).unwrap();
        assert!(json.contains("\"kind\":\"river\""));
        let decoded: SignedCatalogManifest = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, manifest);
    }

    #[test]
    fn stream_delta_envelope_roundtrips_json_with_dtk_stream_v1() {
        let frag = TwoCharFragment::new('9', 'f').unwrap();
        let envelope = StreamDeltaEnvelope {
            stream_schema: DTK_STREAM_SCHEMA_VERSION.to_string(),
            world_id: DEFAULT_WORLD_ID.to_string(),
            genesis_unix_sec: 1_796_600_000,
            existence_seq: 42,
            elapsed_since_genesis_sec: 42,
            health_status: EntropyHealth::Healthy,
            pulse: PublicPulse {
                architect_version: crate::ARCHITECT_VERSION.to_string(),
                spec_sha256: "a".repeat(64),
                tick_unix_sec: 1_796_600_042,
                prev_pulse_hash: "0".repeat(64),
                buoys_merkle_root: "1".repeat(64),
                tide_batch_hash: "2".repeat(64),
                pulse_hash: "3".repeat(64),
                canonical_bytes_hex: "aa".repeat(32),
                signature_hex: "bb".repeat(64),
                health_status: EntropyHealth::Healthy,
                tide_count: 10,
                bio_count: 2,
                maritime_count: 1,
            },
            delta: StreamDeltaPayload {
                active_buoys_count: 1000,
                active_basins_count: 12,
                active_fish_count: 3,
                traveling_fragments: vec![TravelingFragmentDelta {
                    source_kind: "river".to_string(),
                    source_id: "river_amazon".to_string(),
                    lat: -3.1,
                    lon: -60.0,
                    fragment: frag.clone(),
                    observed_hz: Some(1.3),
                }],
                active_school_delta: vec![ActiveFishDelta {
                    fish_id_short: "f001".to_string(),
                    species_id: "koi_master".to_string(),
                    school_id: "atlantic_north".to_string(),
                    is_master: true,
                    kyc_id_verified: true,
                    pulse_state: FishPulseState::Fading,
                    lat: 23.8,
                    lon: -68.4,
                    last_fragment: frag,
                    last_heartbeat_sec: 1_796_599_900,
                    birth_existence_seq: 1,
                    ecg_amplitude: 0.75,
                }],
                basins_merkle_root: "4".repeat(64),
                active_basins: Vec::new(),
            },
        };

        let json = serde_json::to_string(&envelope).unwrap();
        assert!(json.contains("\"stream_schema\":\"DTK_STREAM:v1.0.0\""));
        assert!(json.contains("\"pulse_state\":\"fading\""));
        let decoded: StreamDeltaEnvelope = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, envelope);
    }

    #[test]
    fn basin_state_and_token_claims_roundtrip_with_pulse_end() {
        let pulse_json = serde_json::to_string(&crate::FaceCheckEventKind::PulseEnd).unwrap();
        assert_eq!(pulse_json, "\"pulse_end\"");

        let claim = StatelessTokenClaims {
            key_id: "key-basin-01".to_string(),
            client_name: "mx-river-agent".to_string(),
            basin_id: Some("river:mx-lerma".to_string()),
            scopes: vec!["mcp:push".to_string(), "stream:read".to_string()],
            issued_at_sec: 1_796_600_000,
            expires_at_sec: Some(1_896_600_000),
        };
        let encoded = serde_json::to_string(&claim).unwrap();
        let decoded: StatelessTokenClaims = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, claim);

        let legacy_fish_json = r#"{
            "fish_id_short": "f001",
            "species_id": "koi_master",
            "school_id": "atlantic_north",
            "is_master": true,
            "kyc_id_verified": true,
            "pulse_state": "active",
            "lat": 20.7,
            "lon": -103.3,
            "last_fragment": "4c",
            "last_heartbeat_sec": 1796600000
        }"#;
        let legacy_fish: ActiveFishDelta = serde_json::from_str(legacy_fish_json).unwrap();
        assert_eq!(legacy_fish.birth_existence_seq, 0);
        assert_eq!(legacy_fish.ecg_amplitude, 1.0);

        let legacy_delta_json = r#"{
            "active_buoys_count": 5,
            "active_basins_count": 1,
            "active_fish_count": 1,
            "traveling_fragments": [],
            "active_school_delta": []
        }"#;
        let legacy_delta: StreamDeltaPayload = serde_json::from_str(legacy_delta_json).unwrap();
        assert_eq!(legacy_delta.basins_merkle_root, "");
        assert!(legacy_delta.active_basins.is_empty());

        let unknown_reg = r#"{
            "basin_id": "river:test",
            "display_name": "Test River",
            "kind": "river",
            "expected_hz": 1.0,
            "secret_ip": "1.2.3.4"
        }"#;
        assert!(serde_json::from_str::<BasinRegistrationRequest>(unknown_reg).is_err());

        let pulse_input = crate::BasinPulseInput {
            basin_id: "river:test".into(),
            display_name: "Test River".into(),
            kind: WaterBodyKind::River,
            expected_hz: 1.0,
            approx_city: Some("Guadalajara".into()),
            approx_country: Some("MX".into()),
            approx_lat: Some(20.7),
            approx_lon: Some(-103.3),
            leaf_digest: [7u8; 32],
            fragment: TwoCharFragment::new('4', 'c').unwrap(),
            occurred_at_ms: 1_796_600_000_000,
        };
        let pulse_roundtrip: crate::BasinPulseInput =
            serde_json::from_str(&serde_json::to_string(&pulse_input).unwrap()).unwrap();
        assert_eq!(pulse_roundtrip, pulse_input);
    }
}
