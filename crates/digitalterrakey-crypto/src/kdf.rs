use crate::{
    architect_v1_spec_sha256_hex, derive_bip32_secp256k1, derive_slip0010_ed25519, CryptoError,
};
use argon2::{Algorithm, Argon2, Params, Version};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use bip39::{Language, Mnemonic};
use digitalterrakey_domain::{
    DerivedKeyEnvelope, EntropyHealth, KeyFormat, SecurityTier, TwoCharFragment,
    ARCHITECT_DOMAIN_PREFIX, ARCHITECT_VERSION,
};
use ed25519_dalek::SigningKey;
use hkdf::Hkdf;
use k256::elliptic_curve::sec1::ToEncodedPoint;
use k256::SecretKey as SecpSecretKey;
use rand_core::{CryptoRng, RngCore};
use sha3::{Digest, Sha3_256, Sha3_384, Sha3_512};
use x25519_dalek::{PublicKey as X25519Public, StaticSecret};
use zeroize::{Zeroize, ZeroizeOnDrop};

#[derive(Zeroize, ZeroizeOnDrop)]
pub struct SecretBytes(pub Vec<u8>);

impl SecretBytes {
    pub fn as_slice(&self) -> &[u8] {
        &self.0
    }
}

pub fn compute_client_entropy(micro_trace: &[u8], client_rng_32: &[u8; 32]) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(format!("{ARCHITECT_DOMAIN_PREFIX}:CURSOR_ZOOM").as_bytes());
    hasher.update(&(micro_trace.len() as u64).to_be_bytes());
    hasher.update(micro_trace);
    hasher.update(client_rng_32);
    *hasher.finalize().as_bytes()
}

#[derive(Clone, Copy)]
pub struct KeyDerivationRequest<'a> {
    pub security_tier: SecurityTier,
    pub format: KeyFormat,
    pub tick_unix_sec: i64,
    pub pulse_hash: [u8; 32],
    pub quadkey: u64,
    pub wave_field_vector: [u8; 64],
    pub interactive_picks: &'a [TwoCharFragment],
    pub client_entropy: Option<[u8; 32]>,
    pub derivation_path: Option<&'a str>,
    pub health_status: EntropyHealth,
}

fn stretch_with_argon2(
    ikm: &[u8],
    salt: &[u8],
    m_cost_kib: u32,
    t_cost: u32,
    out_len: usize,
) -> Result<SecretBytes, CryptoError> {
    let params = Params::new(m_cost_kib, t_cost, 1, Some(out_len))
        .map_err(|e| CryptoError::KdfFailed(e.to_string()))?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut out = vec![0u8; out_len];
    argon
        .hash_password_into(ikm, salt, &mut out)
        .map_err(|e| CryptoError::KdfFailed(e.to_string()))?;
    Ok(SecretBytes(out))
}

fn expand_hkdf(
    prk_input: &[u8],
    salt: &[u8],
    info: &[u8],
    len: usize,
) -> Result<SecretBytes, CryptoError> {
    let hk = Hkdf::<Sha3_256>::new(Some(salt), prk_input);
    let mut okm = vec![0u8; len];
    hk.expand(info, &mut okm)
        .map_err(|e| CryptoError::KdfFailed(e.to_string()))?;
    Ok(SecretBytes(okm))
}

pub fn derive_key_material(
    req: KeyDerivationRequest<'_>,
    rng: &mut (impl CryptoRng + RngCore),
) -> Result<DerivedKeyEnvelope, CryptoError> {
    let tier_len = req.security_tier.output_len_bytes();
    let mut os_bytes = SecretBytes(vec![0u8; tier_len]);
    rng.fill_bytes(&mut os_bytes.0);

    let mut mix = blake3::Hasher::new();
    mix.update(format!("{ARCHITECT_DOMAIN_PREFIX}:MASTER_MIX").as_bytes());
    mix.update(ARCHITECT_VERSION.as_bytes());
    mix.update(req.security_tier.tier_id().as_bytes());
    mix.update(&req.wave_field_vector);
    mix.update(&(req.interactive_picks.len() as u32).to_be_bytes());
    for p in req.interactive_picks {
        mix.update(p.as_str().as_bytes());
    }
    if let Some(ce) = &req.client_entropy {
        mix.update(&[1u8]);
        mix.update(ce);
    } else {
        mix.update(&[0u8]);
    }
    mix.update(os_bytes.as_slice());

    let mut xof_buf = SecretBytes(vec![0u8; tier_len]);
    mix.finalize_xof().fill(&mut xof_buf.0);

    let mut salt = Vec::with_capacity(40);
    salt.extend_from_slice(&req.pulse_hash);
    salt.extend_from_slice(&req.quadkey.to_be_bytes());

    let master_seed: SecretBytes = match req.security_tier {
        SecurityTier::T1Orbit => expand_hkdf(
            xof_buf.as_slice(),
            &salt,
            format!("{ARCHITECT_DOMAIN_PREFIX}:T1_ORBIT").as_bytes(),
            16,
        )?,
        SecurityTier::T2Coastal => {
            let mut s3 = Sha3_256::new();
            s3.update(xof_buf.as_slice());
            let mut d: [u8; 32] = s3.finalize().into();
            let res = expand_hkdf(
                &d,
                &salt,
                format!("{ARCHITECT_DOMAIN_PREFIX}:T2_COASTAL").as_bytes(),
                32,
            );
            d.zeroize();
            res?
        }
        SecurityTier::T3Reef => {
            let mut s3 = Sha3_384::new();
            s3.update(xof_buf.as_slice());
            let mut d: [u8; 48] = s3.finalize().into();
            let stretched = stretch_with_argon2(&d, &salt, 16_384, 2, 48);
            d.zeroize();
            let stretched = stretched?;
            expand_hkdf(
                stretched.as_slice(),
                &salt,
                format!("{ARCHITECT_DOMAIN_PREFIX}:T3_REEF").as_bytes(),
                48,
            )?
        }
        SecurityTier::T4FaceToFace => {
            let mut s3 = Sha3_512::new();
            s3.update(xof_buf.as_slice());
            let mut d: [u8; 64] = s3.finalize().into();
            let stretched = stretch_with_argon2(&d, &salt, 65_536, 3, 64);
            d.zeroize();
            let stretched = stretched?;
            expand_hkdf(
                stretched.as_slice(),
                &salt,
                format!("{ARCHITECT_DOMAIN_PREFIX}:T4_FACE_TO_FACE").as_bytes(),
                64,
            )?
        }
    };

    let (secret_material, secret_base64url, public_key_hex, output_bits, used_path) =
        match req.format {
            KeyFormat::RawSeed => {
                let raw = expand_hkdf(
                    master_seed.as_slice(),
                    &salt,
                    format!("{ARCHITECT_DOMAIN_PREFIX}:FMT:RAW_SEED").as_bytes(),
                    tier_len,
                )?;
                (
                    hex::encode(raw.as_slice()),
                    Some(URL_SAFE_NO_PAD.encode(raw.as_slice())),
                    None,
                    tier_len * 8,
                    None,
                )
            }
            KeyFormat::Bip39 => {
                let ent_len = if req.security_tier == SecurityTier::T1Orbit {
                    16
                } else {
                    32
                };
                let ent = expand_hkdf(
                    master_seed.as_slice(),
                    &salt,
                    format!("{ARCHITECT_DOMAIN_PREFIX}:FMT:BIP39").as_bytes(),
                    ent_len,
                )?;
                let mnemonic = Mnemonic::from_entropy_in(Language::English, ent.as_slice())
                    .map_err(|e| CryptoError::KdfFailed(e.to_string()))?;
                (mnemonic.to_string(), None, None, ent_len * 8, None)
            }
            KeyFormat::Ed25519 => {
                let hd_seed = expand_hkdf(
                    master_seed.as_slice(),
                    &salt,
                    format!("{ARCHITECT_DOMAIN_PREFIX}:FMT:ED25519").as_bytes(),
                    32,
                )?;
                let (mut sk, pk, p_used) = if let Some(path) = req.derivation_path {
                    let (sk, pk) = derive_slip0010_ed25519(hd_seed.as_slice(), path)?;
                    (sk, pk, Some(path.to_string()))
                } else {
                    let arr: [u8; 32] = hd_seed.as_slice().try_into().expect("32 bytes");
                    let signing = SigningKey::from_bytes(&arr);
                    (arr, signing.verifying_key().to_bytes(), None)
                };
                let sk_hex = hex::encode(sk);
                sk.zeroize();
                (sk_hex, None, Some(hex::encode(pk)), 256, p_used)
            }
            KeyFormat::Secp256k1 => {
                let hd_seed = expand_hkdf(
                    master_seed.as_slice(),
                    &salt,
                    format!("{ARCHITECT_DOMAIN_PREFIX}:FMT:SECP256K1").as_bytes(),
                    32,
                )?;
                let (mut sk, pk, p_used) = if let Some(path) = req.derivation_path {
                    let (sk, pk) = derive_bip32_secp256k1(hd_seed.as_slice(), path)?;
                    (sk, pk, Some(path.to_string()))
                } else {
                    let secret = SecpSecretKey::from_slice(hd_seed.as_slice())
                        .map_err(|e| CryptoError::KdfFailed(e.to_string()))?;
                    let mut pk_arr = [0u8; 33];
                    pk_arr.copy_from_slice(secret.public_key().to_encoded_point(true).as_bytes());
                    (secret.to_bytes().into(), pk_arr, None)
                };
                let sk_hex = hex::encode(sk);
                sk.zeroize();
                (sk_hex, None, Some(hex::encode(pk)), 256, p_used)
            }
            KeyFormat::X25519 => {
                let raw = expand_hkdf(
                    master_seed.as_slice(),
                    &salt,
                    format!("{ARCHITECT_DOMAIN_PREFIX}:FMT:X25519").as_bytes(),
                    32,
                )?;
                let mut arr: [u8; 32] = raw.as_slice().try_into().expect("32 bytes");
                let static_sk = StaticSecret::from(arr);
                let pk = X25519Public::from(&static_sk);
                let mut static_sk_bytes = static_sk.to_bytes();
                let sk_hex = hex::encode(static_sk_bytes);
                static_sk_bytes.zeroize();
                arr.zeroize();
                (sk_hex, None, Some(hex::encode(pk.to_bytes())), 256, None)
            }
            KeyFormat::SymmetricAead => {
                let raw = expand_hkdf(
                    master_seed.as_slice(),
                    &salt,
                    format!("{ARCHITECT_DOMAIN_PREFIX}:FMT:SYMMETRIC_AEAD").as_bytes(),
                    32,
                )?;
                (
                    hex::encode(raw.as_slice()),
                    Some(URL_SAFE_NO_PAD.encode(raw.as_slice())),
                    None,
                    256,
                    None,
                )
            }
        };

    Ok(DerivedKeyEnvelope {
        architect_version: ARCHITECT_VERSION.to_string(),
        spec_sha256: architect_v1_spec_sha256_hex(),
        security_tier: req.security_tier,
        format: req.format,
        tick_unix_sec: req.tick_unix_sec,
        health_status: req.health_status,
        output_bits,
        derivation_path: used_path,
        public_key_hex,
        secret_material,
        secret_base64url,
    })
}
