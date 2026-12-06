use crate::DomainError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SecurityTier {
    T1Orbit,
    T2Coastal,
    T3Reef,
    T4FaceToFace,
}

impl SecurityTier {
    pub fn from_zoom(zoom: f64) -> Result<Self, DomainError> {
        if !zoom.is_finite() || !(0.0..=30.0).contains(&zoom) {
            return Err(DomainError::InvalidZoom(zoom.to_string()));
        }
        if zoom < 7.0 {
            Ok(Self::T1Orbit)
        } else if zoom < 14.0 {
            Ok(Self::T2Coastal)
        } else if zoom < 20.0 {
            Ok(Self::T3Reef)
        } else {
            Ok(Self::T4FaceToFace)
        }
    }

    pub fn output_len_bytes(self) -> usize {
        match self {
            Self::T1Orbit => 16,
            Self::T2Coastal => 32,
            Self::T3Reef => 48,
            Self::T4FaceToFace => 64,
        }
    }

    pub fn tier_id(self) -> &'static str {
        match self {
            Self::T1Orbit => "T1_ORBIT",
            Self::T2Coastal => "T2_COASTAL",
            Self::T3Reef => "T3_REEF",
            Self::T4FaceToFace => "T4_FACE_TO_FACE",
        }
    }

    pub fn min_tide_fragments(self) -> usize {
        match self {
            Self::T1Orbit => 32,
            Self::T2Coastal | Self::T3Reef | Self::T4FaceToFace => 64,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct TwoCharFragment(String);

impl TwoCharFragment {
    pub fn new(digit: char, alpha: char) -> Result<Self, DomainError> {
        if !digit.is_ascii_digit() || !matches!(alpha, 'a'..='f') {
            return Err(DomainError::InvalidFragment);
        }
        let mut s = String::with_capacity(2);
        s.push(digit);
        s.push(alpha);
        Ok(Self(s))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn canonical_index(&self) -> u8 {
        let bytes = self.0.as_bytes();
        let d = bytes[0] - b'0';
        let a = bytes[1] - b'a';
        d * 6 + a
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum EntropyHealth {
    Healthy,
    Degraded,
    Halted,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum KeyFormat {
    RawSeed,
    Bip39,
    Ed25519,
    Secp256k1,
    X25519,
    SymmetricAead,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct DerivedKeyEnvelope {
    pub architect_version: String,
    pub spec_sha256: String,
    pub security_tier: SecurityTier,
    pub format: KeyFormat,
    pub tick_unix_sec: i64,
    pub health_status: EntropyHealth,
    pub output_bits: usize,
    pub derivation_path: Option<String>,
    pub public_key_hex: Option<String>,
    pub secret_material: String,
    pub secret_base64url: Option<String>,
}
