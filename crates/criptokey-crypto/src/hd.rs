use crate::CryptoError;
use ed25519_dalek::SigningKey;
use hmac::{Hmac, Mac};
use k256::elliptic_curve::sec1::ToEncodedPoint;
use k256::{Scalar, SecretKey as SecpSecretKey};
use sha2::Sha512;
use zeroize::Zeroize;

type HmacSha512 = Hmac<Sha512>;

const HARDENED_BIT: u32 = 0x8000_0000;

fn parse_path(path: &str) -> Result<Vec<(u32, bool)>, CryptoError> {
    let trimmed = path.trim();
    if trimmed == "m" || trimmed == "M" {
        return Ok(Vec::new());
    }
    let rest = trimmed
        .strip_prefix("m/")
        .or_else(|| trimmed.strip_prefix("M/"))
        .ok_or_else(|| CryptoError::InvalidDerivationPath(path.to_string()))?;

    let mut segments = Vec::new();
    for part in rest.split('/') {
        let (num_str, hardened) =
            if let Some(s) = part.strip_suffix('\'').or_else(|| part.strip_suffix('h')) {
                (s, true)
            } else {
                (part, false)
            };
        if num_str.is_empty() || !num_str.bytes().all(|b| b.is_ascii_digit()) {
            return Err(CryptoError::InvalidDerivationPath(path.to_string()));
        }
        let index: u32 = num_str
            .parse()
            .map_err(|_| CryptoError::InvalidDerivationPath(path.to_string()))?;
        if index >= HARDENED_BIT {
            return Err(CryptoError::InvalidDerivationPath(path.to_string()));
        }
        segments.push((index, hardened));
    }
    Ok(segments)
}

pub fn derive_slip0010_ed25519(
    seed: &[u8],
    path: &str,
) -> Result<([u8; 32], [u8; 32]), CryptoError> {
    let segments = parse_path(path)?;
    let mut mac = HmacSha512::new_from_slice(b"ed25519 seed")
        .map_err(|e| CryptoError::KdfFailed(e.to_string()))?;
    mac.update(seed);
    let mut digest = mac.finalize().into_bytes();

    let mut key = [0u8; 32];
    let mut chain_code = [0u8; 32];
    key.copy_from_slice(&digest[..32]);
    chain_code.copy_from_slice(&digest[32..]);
    digest.zeroize();

    for (index, hardened) in segments {
        if !hardened {
            key.zeroize();
            chain_code.zeroize();
            return Err(CryptoError::InvalidDerivationPath(
                "SLIP-0010 Ed25519 requires hardened segments (e.g. m/44'/501'/0')".to_string(),
            ));
        }
        let mut child_mac = HmacSha512::new_from_slice(&chain_code)
            .map_err(|e| CryptoError::KdfFailed(e.to_string()))?;
        child_mac.update(&[0u8]);
        child_mac.update(&key);
        child_mac.update(&(index | HARDENED_BIT).to_be_bytes());
        let mut child_digest = child_mac.finalize().into_bytes();
        key.copy_from_slice(&child_digest[..32]);
        chain_code.copy_from_slice(&child_digest[32..]);
        child_digest.zeroize();
    }

    let signing = SigningKey::from_bytes(&key);
    let pub_key = signing.verifying_key().to_bytes();
    chain_code.zeroize();
    Ok((key, pub_key))
}

pub fn derive_bip32_secp256k1(
    seed: &[u8],
    path: &str,
) -> Result<([u8; 32], [u8; 33]), CryptoError> {
    let segments = parse_path(path)?;
    let mut mac = HmacSha512::new_from_slice(b"Bitcoin seed")
        .map_err(|e| CryptoError::KdfFailed(e.to_string()))?;
    mac.update(seed);
    let mut digest = mac.finalize().into_bytes();

    let mut key = [0u8; 32];
    let mut chain_code = [0u8; 32];
    key.copy_from_slice(&digest[..32]);
    chain_code.copy_from_slice(&digest[32..]);
    digest.zeroize();

    let secret_res = SecpSecretKey::from_slice(&key);
    key.zeroize();
    let mut secret = match secret_res {
        Ok(s) => s,
        Err(e) => {
            chain_code.zeroize();
            return Err(CryptoError::KdfFailed(e.to_string()));
        }
    };

    for (index, hardened) in segments {
        let mut child_mac = HmacSha512::new_from_slice(&chain_code)
            .map_err(|e| CryptoError::KdfFailed(e.to_string()))?;
        if hardened {
            child_mac.update(&[0u8]);
            child_mac.update(&secret.to_bytes());
            child_mac.update(&(index | HARDENED_BIT).to_be_bytes());
        } else {
            let pub_point = secret.public_key().to_encoded_point(true);
            child_mac.update(pub_point.as_bytes());
            child_mac.update(&index.to_be_bytes());
        }
        let mut child_digest = child_mac.finalize().into_bytes();
        // BIP-32 requires parse256(IL) != 0 and parse256(IL) < n (validated by SecretKey::from_slice).
        let il_secret = match SecpSecretKey::from_slice(&child_digest[..32]) {
            Ok(s) => s,
            Err(_) => {
                child_digest.zeroize();
                chain_code.zeroize();
                return Err(CryptoError::KdfFailed("derived invalid child scalar".into()));
            }
        };
        let il_scalar: Scalar = *il_secret.to_nonzero_scalar().as_ref();
        let parent_scalar: Scalar = *secret.to_nonzero_scalar().as_ref();
        let child_scalar = parent_scalar + il_scalar;
        if bool::from(child_scalar.is_zero()) {
            child_digest.zeroize();
            chain_code.zeroize();
            return Err(CryptoError::KdfFailed("derived zero child key".into()));
        }
        let mut child_bytes = child_scalar.to_bytes();
        let next_secret = SecpSecretKey::from_slice(&child_bytes);
        child_bytes.zeroize();
        secret = match next_secret {
            Ok(s) => s,
            Err(e) => {
                child_digest.zeroize();
                chain_code.zeroize();
                return Err(CryptoError::KdfFailed(e.to_string()));
            }
        };
        chain_code.copy_from_slice(&child_digest[32..]);
        child_digest.zeroize();
    }

    let priv_bytes: [u8; 32] = secret.to_bytes().into();
    let pub_compressed = secret.public_key().to_encoded_point(true);
    let mut pub_arr = [0u8; 33];
    pub_arr.copy_from_slice(pub_compressed.as_bytes());
    chain_code.zeroize();
    Ok((priv_bytes, pub_arr))
}
