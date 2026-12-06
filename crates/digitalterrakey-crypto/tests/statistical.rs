use digitalterrakey_crypto::*;
use digitalterrakey_domain::*;
use rand_core::OsRng;

#[test]
fn slip0010_ed25519_matches_official_test_vector_1() {
    // Official SLIP-0010 Ed25519 Test Vector 1: seed = 000102030405060708090a0b0c0d0e0f
    let seed = hex::decode("000102030405060708090a0b0c0d0e0f").unwrap();
    let (master_priv, _) = derive_slip0010_ed25519(&seed, "m").unwrap();
    assert_eq!(
        hex::encode(master_priv),
        "2b4be7f19ee27bbf30c667b642d5f4aa69fd169872f8fc3059c08ebae2eb19e7"
    );
    let (child_priv, _) = derive_slip0010_ed25519(&seed, "m/0'").unwrap();
    assert_eq!(
        hex::encode(child_priv),
        "68e0fe46dfb67e368c75379acec591dad19df3cde26e63b93a8e704f1dade7a3"
    );
}

#[test]
fn bip32_secp256k1_matches_official_test_vector_1() {
    // Official BIP-32 Test Vector 1: seed = 000102030405060708090a0b0c0d0e0f
    let seed = hex::decode("000102030405060708090a0b0c0d0e0f").unwrap();
    let (master_priv, _) = derive_bip32_secp256k1(&seed, "m").unwrap();
    assert_eq!(
        hex::encode(master_priv),
        "e8f32e723decf4051aefac8e2c93c9c5b214313817cdb01a1494b917c8436b35"
    );
    let (child_priv, _) = derive_bip32_secp256k1(&seed, "m/0'").unwrap();
    assert_eq!(
        hex::encode(child_priv),
        "edb2e14f9ee77d26dd93b4ecede8d16ed408ce149b6cd80b0715a2d911a0afea"
    );
}

#[test]
fn all_security_tiers_and_formats_produce_exact_lengths() {
    let tiers = [
        (SecurityTier::T1Orbit, 128, 12),
        (SecurityTier::T2Coastal, 256, 24),
        (SecurityTier::T3Reef, 384, 24),
        (SecurityTier::T4FaceToFace, 512, 24),
    ];
    for (tier, expected_bits, expected_words) in tiers {
        let req_raw = KeyDerivationRequest {
            security_tier: tier,
            format: KeyFormat::RawSeed,
            tick_unix_sec: 1700000001,
            pulse_hash: [7u8; 32],
            quadkey: 0x0123_4567_89ab_cdef,
            wave_field_vector: [3u8; 64],
            interactive_picks: &[],
            client_entropy: Some([9u8; 32]),
            derivation_path: None,
            health_status: EntropyHealth::Healthy,
        };
        let env = derive_key_material(req_raw, &mut OsRng).unwrap();
        assert_eq!(env.output_bits, expected_bits);
        assert_eq!(hex::decode(&env.secret_material).unwrap().len(), expected_bits / 8);
        assert!(env.secret_base64url.is_some());

        let req_bip = KeyDerivationRequest {
            format: KeyFormat::Bip39,
            ..req_raw
        };
        let env_bip = derive_key_material(req_bip, &mut OsRng).unwrap();
        assert_eq!(env_bip.secret_material.split_whitespace().count(), expected_words);
    }

    // Ed25519 SLIP-0010, secp256k1 BIP-32, X25519, SymmetricAead (with and without paths)
    for (fmt, path) in [
        (KeyFormat::Ed25519, Some("m/44'/501'/0'/0'")),
        (KeyFormat::Ed25519, None),
        (KeyFormat::Secp256k1, Some("m/44'/60'/0'/0/0")),
        (KeyFormat::Secp256k1, None),
        (KeyFormat::X25519, None),
        (KeyFormat::SymmetricAead, None),
    ] {
        let req = KeyDerivationRequest {
            security_tier: SecurityTier::T2Coastal,
            format: fmt,
            tick_unix_sec: 1700000001,
            pulse_hash: [5u8; 32],
            quadkey: 42,
            wave_field_vector: [1u8; 64],
            interactive_picks: &[],
            client_entropy: None,
            derivation_path: path,
            health_status: EntropyHealth::Healthy,
        };
        let env = derive_key_material(req, &mut OsRng).unwrap();
        assert_eq!(hex::decode(&env.secret_material).unwrap().len(), 32);
        assert_eq!(env.derivation_path.as_deref(), path);
        match fmt {
            KeyFormat::Ed25519 | KeyFormat::X25519 => {
                assert_eq!(hex::decode(env.public_key_hex.as_ref().unwrap()).unwrap().len(), 32);
            }
            KeyFormat::Secp256k1 => {
                assert_eq!(hex::decode(env.public_key_hex.as_ref().unwrap()).unwrap().len(), 33);
            }
            KeyFormat::SymmetricAead => {
                assert!(env.public_key_hex.is_none());
                assert!(env.secret_base64url.is_some());
            }
            _ => {}
        }
    }
}

#[test]
fn statistical_randomness_ten_thousand_keys_pass_uniformity_and_entropy() {
    let mut byte_counts = [0u64; 256];
    let mut one_bits: u64 = 0;
    let total_keys = 10_000usize;
    let total_bytes = (total_keys * 32) as f64;

    for i in 0..total_keys {
        let mut wf = [0u8; 64];
        wf[..8].copy_from_slice(&(i as u64).to_be_bytes());
        let req = KeyDerivationRequest {
            security_tier: SecurityTier::T2Coastal,
            format: KeyFormat::RawSeed,
            tick_unix_sec: 1700000000 + i as i64,
            pulse_hash: [1u8; 32],
            quadkey: i as u64,
            wave_field_vector: wf,
            interactive_picks: &[],
            client_entropy: None,
            derivation_path: None,
            health_status: EntropyHealth::Healthy,
        };
        let env = derive_key_material(req, &mut OsRng).unwrap();
        let bytes = hex::decode(&env.secret_material).unwrap();
        for b in bytes {
            byte_counts[b as usize] += 1;
            one_bits += b.count_ones() as u64;
        }
    }

    // 1. Bit balance within 50% ± 1%
    let bit_ratio = one_bits as f64 / (total_bytes * 8.0);
    assert!(
        (0.49..=0.51).contains(&bit_ratio),
        "bit ratio out of range: {bit_ratio}"
    );

    // 2. Shannon entropy >= 7.98 bits/byte
    let shannon: f64 = byte_counts
        .iter()
        .filter(|&&c| c > 0)
        .map(|&c| {
            let p = c as f64 / total_bytes;
            -p * p.log2()
        })
        .sum();
    assert!(shannon >= 7.98, "shannon entropy too low: {shannon}");

    // 3. Chi-square for df=255 (critical value at p=0.01 is ~310.46)
    let expected = total_bytes / 256.0;
    let chi_sq: f64 = byte_counts
        .iter()
        .map(|&c| {
            let diff = c as f64 - expected;
            (diff * diff) / expected
        })
        .sum();
    assert!(chi_sq < 325.0, "chi-square failed uniformity: {chi_sq}");
}

#[test]
fn secret_bytes_implements_zeroize_on_drop_and_client_entropy_is_domain_separated() {
    fn assert_zeroize_on_drop<T: zeroize::ZeroizeOnDrop>() {}
    assert_zeroize_on_drop::<SecretBytes>();

    let s = SecretBytes(vec![1, 2, 3, 4]);
    assert_eq!(s.as_slice(), &[1, 2, 3, 4]);

    let rng_bytes = [0x42u8; 32];
    let ce1 = compute_client_entropy(b"cursor-trace-alpha", &rng_bytes);
    let ce2 = compute_client_entropy(b"cursor-trace-alpha", &rng_bytes);
    let ce3 = compute_client_entropy(b"cursor-trace-beta", &rng_bytes);
    assert_eq!(ce1, ce2);
    assert_ne!(ce1, ce3);
}

#[test]
fn hd_derivation_validates_paths_and_interactive_picks_affect_output() {
    let seed = hex::decode("000102030405060708090a0b0c0d0e0f").unwrap();
    // SLIP-0010 must reject non-hardened segment and malformed paths
    assert!(matches!(
        derive_slip0010_ed25519(&seed, "m/0"),
        Err(CryptoError::InvalidDerivationPath(_))
    ));
    assert!(matches!(
        derive_slip0010_ed25519(&seed, "invalid"),
        Err(CryptoError::InvalidDerivationPath(_))
    ));
    assert!(matches!(
        derive_bip32_secp256k1(&seed, "m/"),
        Err(CryptoError::InvalidDerivationPath(_))
    ));
    assert!(matches!(
        derive_bip32_secp256k1(&seed, "m/2147483648"),
        Err(CryptoError::InvalidDerivationPath(_))
    ));

    // Interactive picks affect derived key deterministically using a fixed mock CryptoRng
    struct ZeroRng;
    impl rand_core::RngCore for ZeroRng {
        fn next_u32(&mut self) -> u32 { 0 }
        fn next_u64(&mut self) -> u64 { 0 }
        fn fill_bytes(&mut self, dest: &mut [u8]) { dest.fill(0); }
        fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), rand_core::Error> {
            dest.fill(0);
            Ok(())
        }
    }
    impl rand_core::CryptoRng for ZeroRng {}

    let picks_a = [TwoCharFragment::new('1', 'a').unwrap()];
    let picks_b = [TwoCharFragment::new('2', 'b').unwrap()];
    let base_req = KeyDerivationRequest {
        security_tier: SecurityTier::T2Coastal,
        format: KeyFormat::RawSeed,
        tick_unix_sec: 1700000001,
        pulse_hash: [5u8; 32],
        quadkey: 42,
        wave_field_vector: [1u8; 64],
        interactive_picks: &picks_a,
        client_entropy: None,
        derivation_path: None,
        health_status: EntropyHealth::Healthy,
    };
    let env1 = derive_key_material(base_req, &mut ZeroRng).unwrap();
    let env2 = derive_key_material(base_req, &mut ZeroRng).unwrap();
    let env3 = derive_key_material(
        KeyDerivationRequest { interactive_picks: &picks_b, ..base_req },
        &mut ZeroRng,
    )
    .unwrap();
    assert_eq!(env1.secret_material, env2.secret_material);
    assert_ne!(env1.secret_material, env3.secret_material);
}
