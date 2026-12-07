use crate::{architect_v1_spec_sha256, CryptoError};
use digitalterrakey_domain::{
    EntropyHealth, PublicPulse, ARCHITECT_DOMAIN_PREFIX, ARCHITECT_VERSION, PROTOCOL_BINARY_VERSION,
};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use sha3::{Digest, Sha3_256};
use subtle::ConstantTimeEq;

pub fn canonical_pulse_bytes(
    architect_version: &str,
    spec_sha256: &[u8; 32],
    tick_unix_sec: i64,
    prev_pulse_hash: &[u8; 32],
    buoys_merkle_root: &[u8; 32],
    tide_batch_hash: &[u8; 32],
) -> Vec<u8> {
    let v_bytes = architect_version.as_bytes();
    let mut out = Vec::with_capacity(2 + 2 + v_bytes.len() + 32 + 8 + 32 + 32 + 32);
    out.extend_from_slice(&PROTOCOL_BINARY_VERSION.to_be_bytes());
    out.extend_from_slice(&(v_bytes.len() as u16).to_be_bytes());
    out.extend_from_slice(v_bytes);
    out.extend_from_slice(spec_sha256);
    out.extend_from_slice(&tick_unix_sec.to_be_bytes());
    out.extend_from_slice(prev_pulse_hash);
    out.extend_from_slice(buoys_merkle_root);
    out.extend_from_slice(tide_batch_hash);
    out
}

pub fn hash_canonical_pulse(canonical_bytes: &[u8]) -> [u8; 32] {
    let mut hasher = Sha3_256::new();
    hasher.update(format!("{ARCHITECT_DOMAIN_PREFIX}:PUBLIC_PULSE").as_bytes());
    hasher.update(canonical_bytes);
    hasher.finalize().into()
}

pub struct BeaconSigner {
    signing_key: SigningKey,
}

impl BeaconSigner {
    pub fn from_seed(seed: [u8; 32]) -> Self {
        Self {
            signing_key: SigningKey::from_bytes(&seed),
        }
    }

    pub fn public_key_hex(&self) -> String {
        hex::encode(self.signing_key.verifying_key().to_bytes())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn sign_pulse(
        &self,
        tick_unix_sec: i64,
        prev_pulse_hash: [u8; 32],
        buoys_merkle_root: [u8; 32],
        tide_batch_hash: [u8; 32],
        health_status: EntropyHealth,
        tide_count: u32,
        bio_count: u32,
        maritime_count: u32,
    ) -> PublicPulse {
        let spec_sha = architect_v1_spec_sha256();
        let canonical = canonical_pulse_bytes(
            ARCHITECT_VERSION,
            &spec_sha,
            tick_unix_sec,
            &prev_pulse_hash,
            &buoys_merkle_root,
            &tide_batch_hash,
        );
        let pulse_hash = hash_canonical_pulse(&canonical);
        let sig: Signature = self.signing_key.sign(&pulse_hash);

        PublicPulse {
            architect_version: ARCHITECT_VERSION.to_string(),
            spec_sha256: hex::encode(spec_sha),
            tick_unix_sec,
            prev_pulse_hash: hex::encode(prev_pulse_hash),
            buoys_merkle_root: hex::encode(buoys_merkle_root),
            tide_batch_hash: hex::encode(tide_batch_hash),
            pulse_hash: hex::encode(pulse_hash),
            canonical_bytes_hex: hex::encode(canonical),
            signature_hex: hex::encode(sig.to_bytes()),
            health_status,
            tide_count,
            bio_count,
            maritime_count,
        }
    }

    pub fn sign_place_probe(
        &self,
        place_id: &str,
        name: &str,
        quadkey: u64,
        presence_state: digitalterrakey_domain::PresenceState,
        tick_unix_sec: i64,
        pulse_hash: &[u8; 32],
    ) -> ([u8; 32], digitalterrakey_domain::TwoCharFragment, String) {
        let state_tag: &[u8] = match presence_state {
            digitalterrakey_domain::PresenceState::PhysicalAndDigital => b"physical_and_digital",
            digitalterrakey_domain::PresenceState::DigitalOnly => b"digital_only",
            digitalterrakey_domain::PresenceState::PhysicalOnly => b"physical_only",
        };
        let mut h = Sha3_256::new();
        h.update(format!("{ARCHITECT_DOMAIN_PREFIX}:PLACE_PROBE").as_bytes());
        h.update((place_id.len() as u32).to_be_bytes());
        h.update(place_id.as_bytes());
        h.update((name.len() as u32).to_be_bytes());
        h.update(name.as_bytes());
        h.update(quadkey.to_be_bytes());
        h.update(state_tag);
        h.update(tick_unix_sec.to_be_bytes());
        h.update(pulse_hash);
        let digest: [u8; 32] = h.finalize().into();
        let frag = crate::extract_two_char_from_digest(&digest);
        let sig: Signature = self.signing_key.sign(&digest);
        (digest, frag, hex::encode(sig.to_bytes()))
    }

    /// Hashes `payload_bytes` with domain-separated BLAKE3 and signs the digest with Ed25519.
    /// Returns `(cid_blake3_hex, signature_hex)`.
    pub fn sign_catalog_bytes(&self, payload_bytes: &[u8]) -> (String, String) {
        let cid = hash_catalog_bytes(payload_bytes);
        let sig: Signature = self.signing_key.sign(&cid);
        (hex::encode(cid), hex::encode(sig.to_bytes()))
    }
}

/// Computes the domain-separated BLAKE3 CID (`DIGITALTERRAKEY:ARCH:v1:CATALOG_MANIFEST`)
/// for canonical catalog payload bytes.
pub fn hash_catalog_bytes(payload_bytes: &[u8]) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(format!("{ARCHITECT_DOMAIN_PREFIX}:CATALOG_MANIFEST").as_bytes());
    hasher.update(payload_bytes);
    *hasher.finalize().as_bytes()
}

/// Verifies a catalog payload's domain-separated BLAKE3 CID and strict Ed25519 signature.
pub fn verify_catalog_bytes(
    payload_bytes: &[u8],
    expected_cid_hex: &str,
    signature_hex: &str,
    public_key_hex: &str,
) -> Result<(), CryptoError> {
    let verifying_key = decode_verifying_key(public_key_hex)?;
    let expected_cid: [u8; 32] = hex::decode(expected_cid_hex)
        .map_err(|e| CryptoError::InvalidHex(e.to_string()))?
        .try_into()
        .map_err(|_| CryptoError::CatalogHashMismatch)?;
    let actual_cid = hash_catalog_bytes(payload_bytes);
    if !bool::from(actual_cid.ct_eq(&expected_cid)) || hex::encode(actual_cid) != expected_cid_hex {
        return Err(CryptoError::CatalogHashMismatch);
    }
    let sig_bytes: [u8; 64] = hex::decode(signature_hex)
        .map_err(|e| CryptoError::InvalidHex(e.to_string()))?
        .try_into()
        .map_err(|_| CryptoError::InvalidSignature)?;
    let sig = Signature::from_bytes(&sig_bytes);
    verifying_key
        .verify_strict(&actual_cid, &sig)
        .map_err(|_| CryptoError::InvalidSignature)
}

fn decode_verifying_key(public_key_hex: &str) -> Result<VerifyingKey, CryptoError> {
    let pk_bytes =
        hex::decode(public_key_hex).map_err(|e| CryptoError::InvalidHex(e.to_string()))?;
    let pk_arr: [u8; 32] = pk_bytes.try_into().map_err(|v: Vec<u8>| CryptoError::InvalidKeyLength {
        expected: 32,
        actual: v.len(),
    })?;
    VerifyingKey::from_bytes(&pk_arr).map_err(|_| CryptoError::InvalidSignature)
}

pub fn verify_place_signature(
    place_hash_hex: &str,
    signature_hex: &str,
    public_key_hex: &str,
) -> Result<(), CryptoError> {
    let vk = decode_verifying_key(public_key_hex)?;
    let hash_bytes: [u8; 32] = hex::decode(place_hash_hex)
        .map_err(|e| CryptoError::InvalidHex(e.to_string()))?
        .try_into()
        .map_err(|_| CryptoError::PulseHashMismatch)?;
    let sig_bytes: [u8; 64] = hex::decode(signature_hex)
        .map_err(|e| CryptoError::InvalidHex(e.to_string()))?
        .try_into()
        .map_err(|_| CryptoError::InvalidSignature)?;
    vk.verify_strict(&hash_bytes, &Signature::from_bytes(&sig_bytes))
        .map_err(|_| CryptoError::InvalidSignature)
}

pub fn verify_public_pulse(pulse: &PublicPulse, public_key_hex: &str) -> Result<(), CryptoError> {
    let verifying_key = decode_verifying_key(public_key_hex)?;

    let spec_sha: [u8; 32] = hex::decode(&pulse.spec_sha256)
        .map_err(|e| CryptoError::InvalidHex(e.to_string()))?
        .try_into()
        .map_err(|_| CryptoError::PulseHashMismatch)?;
    let prev: [u8; 32] = hex::decode(&pulse.prev_pulse_hash)
        .map_err(|e| CryptoError::InvalidHex(e.to_string()))?
        .try_into()
        .map_err(|_| CryptoError::PulseHashMismatch)?;
    let merkle: [u8; 32] = hex::decode(&pulse.buoys_merkle_root)
        .map_err(|e| CryptoError::InvalidHex(e.to_string()))?
        .try_into()
        .map_err(|_| CryptoError::PulseHashMismatch)?;
    let tide: [u8; 32] = hex::decode(&pulse.tide_batch_hash)
        .map_err(|e| CryptoError::InvalidHex(e.to_string()))?
        .try_into()
        .map_err(|_| CryptoError::PulseHashMismatch)?;

    let expected_canonical = canonical_pulse_bytes(
        &pulse.architect_version,
        &spec_sha,
        pulse.tick_unix_sec,
        &prev,
        &merkle,
        &tide,
    );
    if hex::encode(&expected_canonical) != pulse.canonical_bytes_hex {
        return Err(CryptoError::PulseHashMismatch);
    }

    let expected_hash = hash_canonical_pulse(&expected_canonical);
    if hex::encode(expected_hash) != pulse.pulse_hash {
        return Err(CryptoError::PulseHashMismatch);
    }

    let sig_bytes: [u8; 64] = hex::decode(&pulse.signature_hex)
        .map_err(|e| CryptoError::InvalidHex(e.to_string()))?
        .try_into()
        .map_err(|_| CryptoError::InvalidSignature)?;
    let sig = Signature::from_bytes(&sig_bytes);
    verifying_key
        .verify_strict(&expected_hash, &sig)
        .map_err(|_| CryptoError::InvalidSignature)
}
