use crate::{architect_v1_spec_sha256, CryptoError};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use digitalterrakey_domain::{
    BioSnapshotReceipt, EntropyHealth, FaceCheckEventKind, IdentityTier, PublicPulse,
    SignedBioSnapshotReceipt, StatelessTokenClaims, ARCHITECT_DOMAIN_PREFIX, ARCHITECT_VERSION,
    DTK_LIVE_TOKEN_PREFIX, DTK_STREAM_TOKEN_PREFIX, PROTOCOL_BINARY_VERSION,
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

    /// Mints a stateless Ed25519-signed token (`dtk_stream_*` or `dtk_live_*`).
    pub fn mint_stateless_token(
        &self,
        prefix: &str,
        claims: &StatelessTokenClaims,
    ) -> Result<String, CryptoError> {
        if prefix != DTK_STREAM_TOKEN_PREFIX && prefix != DTK_LIVE_TOKEN_PREFIX {
            return Err(CryptoError::InvalidToken(
                "unsupported stateless token prefix".to_string(),
            ));
        }
        let payload_bytes =
            serde_json::to_vec(claims).map_err(|e| CryptoError::Serialization(e.to_string()))?;
        let digest = hash_stateless_token_payload(prefix, &payload_bytes);
        let sig: Signature = self.signing_key.sign(&digest);
        let payload_b64 = URL_SAFE_NO_PAD.encode(&payload_bytes);
        let sig_b64 = URL_SAFE_NO_PAD.encode(sig.to_bytes());
        Ok(format!("{prefix}{payload_b64}.{sig_b64}"))
    }

    /// Signs a `BioSnapshotReceipt` with domain-separated BLAKE3 and Ed25519.
    pub fn sign_bio_receipt(
        &self,
        receipt: &BioSnapshotReceipt,
    ) -> Result<SignedBioSnapshotReceipt, CryptoError> {
        let digest = hash_bio_receipt(receipt);
        let sig: Signature = self.signing_key.sign(&digest);
        Ok(SignedBioSnapshotReceipt {
            receipt: receipt.clone(),
            beacon_pubkey_hex: self.public_key_hex(),
            receipt_hash_hex: hex::encode(digest),
            signature_hex: hex::encode(sig.to_bytes()),
        })
    }
}

fn hash_stateless_token_payload(prefix: &str, payload_bytes: &[u8]) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(format!("{ARCHITECT_DOMAIN_PREFIX}:STATELESS_TOKEN").as_bytes());
    hasher.update(&(prefix.len() as u32).to_be_bytes());
    hasher.update(prefix.as_bytes());
    hasher.update(&(payload_bytes.len() as u64).to_be_bytes());
    hasher.update(payload_bytes);
    *hasher.finalize().as_bytes()
}

/// Verifies a stateless Ed25519 token (`dtk_stream_*` or `dtk_live_*`) and checks expiration.
pub fn verify_stateless_token(
    token: &str,
    public_key_hex: &str,
    now_sec: i64,
) -> Result<(String, StatelessTokenClaims), CryptoError> {
    let verifying_key = decode_verifying_key(public_key_hex)?;
    let (prefix, rest) = if let Some(rest) = token.strip_prefix(DTK_STREAM_TOKEN_PREFIX) {
        (DTK_STREAM_TOKEN_PREFIX, rest)
    } else if let Some(rest) = token.strip_prefix(DTK_LIVE_TOKEN_PREFIX) {
        (DTK_LIVE_TOKEN_PREFIX, rest)
    } else {
        return Err(CryptoError::InvalidToken(
            "missing or unknown token prefix".to_string(),
        ));
    };

    let (payload_b64, sig_b64) = rest
        .split_once('.')
        .ok_or_else(|| CryptoError::InvalidToken("malformed token structure".to_string()))?;
    if payload_b64.is_empty() || sig_b64.is_empty() || sig_b64.contains('.') {
        return Err(CryptoError::InvalidToken(
            "malformed token segments".to_string(),
        ));
    }

    let payload_bytes = URL_SAFE_NO_PAD
        .decode(payload_b64)
        .map_err(|e| CryptoError::InvalidToken(e.to_string()))?;
    let sig_vec = URL_SAFE_NO_PAD
        .decode(sig_b64)
        .map_err(|e| CryptoError::InvalidToken(e.to_string()))?;
    let sig_bytes: [u8; 64] = sig_vec
        .try_into()
        .map_err(|_| CryptoError::InvalidSignature)?;

    let digest = hash_stateless_token_payload(prefix, &payload_bytes);
    let sig = Signature::from_bytes(&sig_bytes);
    verifying_key
        .verify_strict(&digest, &sig)
        .map_err(|_| CryptoError::InvalidSignature)?;

    let claims: StatelessTokenClaims = serde_json::from_slice(&payload_bytes)
        .map_err(|e| CryptoError::Serialization(e.to_string()))?;
    if let Some(exp) = claims.expires_at_sec {
        if now_sec > exp {
            return Err(CryptoError::TokenExpired);
        }
    }

    Ok((prefix.to_string(), claims))
}

fn hash_bio_receipt(receipt: &BioSnapshotReceipt) -> [u8; 32] {
    let kind_tag: &[u8] = match receipt.event_kind {
        FaceCheckEventKind::Birth => b"birth",
        FaceCheckEventKind::Heartbeat => b"heartbeat",
        FaceCheckEventKind::Consume => b"consume",
        FaceCheckEventKind::PulseEnd => b"pulse_end",
    };
    let tier_tag: &[u8] = match receipt.identity_tier {
        IdentityTier::Unverified => b"unverified",
        IdentityTier::BiometricOnly => b"biometric_only",
        IdentityTier::KycIdVerified => b"kyc_id_verified",
    };
    let mut hasher = blake3::Hasher::new();
    hasher.update(format!("{ARCHITECT_DOMAIN_PREFIX}:BIO_RECEIPT").as_bytes());
    hasher.update(&(receipt.receipt_id.len() as u32).to_be_bytes());
    hasher.update(receipt.receipt_id.as_bytes());
    hasher.update(&(receipt.fish_id.len() as u32).to_be_bytes());
    hasher.update(receipt.fish_id.as_bytes());
    hasher.update(&(kind_tag.len() as u32).to_be_bytes());
    hasher.update(kind_tag);
    hasher.update(&(tier_tag.len() as u32).to_be_bytes());
    hasher.update(tier_tag);
    hasher.update(receipt.extracted_fragment.as_str().as_bytes());
    hasher.update(&receipt.tick_unix_sec.to_be_bytes());
    hasher.update(&(receipt.pulse_hash.len() as u32).to_be_bytes());
    hasher.update(receipt.pulse_hash.as_bytes());
    hasher.update(&receipt.occurred_at_ms.to_be_bytes());
    *hasher.finalize().as_bytes()
}

/// Verifies a `SignedBioSnapshotReceipt` against `public_key_hex` (fail-closed).
pub fn verify_bio_receipt(
    signed: &SignedBioSnapshotReceipt,
    public_key_hex: &str,
) -> Result<(), CryptoError> {
    let verifying_key = decode_verifying_key(public_key_hex)?;
    if signed.beacon_pubkey_hex != hex::encode(verifying_key.to_bytes()) {
        return Err(CryptoError::InvalidSignature);
    }
    let expected_hash: [u8; 32] = hex::decode(&signed.receipt_hash_hex)
        .map_err(|e| CryptoError::InvalidHex(e.to_string()))?
        .try_into()
        .map_err(|_| CryptoError::PulseHashMismatch)?;
    let actual_hash = hash_bio_receipt(&signed.receipt);
    if !bool::from(actual_hash.ct_eq(&expected_hash))
        || hex::encode(actual_hash) != signed.receipt_hash_hex
    {
        return Err(CryptoError::PulseHashMismatch);
    }
    let sig_bytes: [u8; 64] = hex::decode(&signed.signature_hex)
        .map_err(|e| CryptoError::InvalidHex(e.to_string()))?
        .try_into()
        .map_err(|_| CryptoError::InvalidSignature)?;
    let sig = Signature::from_bytes(&sig_bytes);
    verifying_key
        .verify_strict(&actual_hash, &sig)
        .map_err(|_| CryptoError::InvalidSignature)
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
