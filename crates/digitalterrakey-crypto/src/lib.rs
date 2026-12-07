pub mod beacon;
pub mod fragment;
pub mod hd;
pub mod kdf;
pub mod merkle;

pub use beacon::*;
pub use fragment::*;
pub use hd::*;
pub use kdf::*;
pub use merkle::*;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum CryptoError {
    #[error("invalid hex encoding: {0}")]
    InvalidHex(String),
    #[error("invalid key length: expected {expected}, got {actual}")]
    InvalidKeyLength { expected: usize, actual: usize },
    #[error("invalid signature")]
    InvalidSignature,
    #[error("canonical pulse hash mismatch")]
    PulseHashMismatch,
    #[error("catalog hash mismatch")]
    CatalogHashMismatch,
    #[error("invalid HD derivation path: {0}")]
    InvalidDerivationPath(String),
    #[error("kdf failure: {0}")]
    KdfFailed(String),
    #[error("invalid token: {0}")]
    InvalidToken(String),
    #[error("stateless token expired")]
    TokenExpired,
    #[error("serialization failure: {0}")]
    Serialization(String),
}

#[cfg(test)]
mod part1_tests {
    use super::*;
    use digitalterrakey_domain::*;

    #[test]
    fn extract_two_char_handles_normal_and_both_fallbacks() {
        // Normal: 0x0a => "0a...", first digit '0', first alpha 'a'
        let mut d_norm = [0u8; 32];
        d_norm[0] = 0x7c;
        assert_eq!(extract_two_char_from_digest(&d_norm).as_str(), "7c");

        // All alpha hex: 0xaa repeated -> fallback digit = 0xaa % 10 = 170 % 10 = 0
        let d_all_alpha = [0xaa_u8; 32];
        assert_eq!(extract_two_char_from_digest(&d_all_alpha).as_str(), "0a");

        // All decimal hex: 0x12 repeated -> fallback alpha = b"abcdef"[0x12 % 6] = b"abcdef"[0] = 'a'
        let d_all_digits = [0x12_u8; 32];
        assert_eq!(extract_two_char_from_digest(&d_all_digits).as_str(), "1a");
    }

    #[test]
    fn merkle_proof_verifies_every_buoy_and_rejects_tampering() {
        let states: Vec<BuoyTickState> = (0..5)
            .map(|i| BuoyTickState {
                buoy_id: format!("NDBC-4100{i}"),
                name: format!("Buoy {i}"),
                source_kind: BuoySourceKind::NoaaNdbc,
                lat: 20.0 + i as f64,
                lon: -80.0 - i as f64,
                root_hex: hex::encode(compute_buoy_root(&format!("NDBC-4100{i}"), 1700000000000, b"wave=1.2m")),
                current_fragment: TwoCharFragment::new(char::from(b'0' + i as u8), 'a').unwrap(),
                last_observed_at_ms: 1700000000000,
            })
            .collect();

        let tree = BuoyMerkleTree::from_buoy_states(&states);
        for s in &states {
            let mut proof = tree.proof_for_buoy(1700000001, &s.buoy_id).expect("proof exists");
            assert!(verify_merkle_proof(&proof));
            // Tamper leaf
            proof.leaf_hex = "00".repeat(32);
            assert!(!verify_merkle_proof(&proof));
        }

        // Empty tree produces deterministic root and returns None for proofs
        let empty_tree = BuoyMerkleTree::from_buoy_states(&[]);
        assert_ne!(empty_tree.root(), [0u8; 32]);
        assert!(empty_tree.proof_for_buoy(1700000001, "NDBC-41000").is_none());
    }

    #[test]
    fn canonical_pulse_signing_and_verification_roundtrip() {
        let signer = BeaconSigner::from_seed([42u8; 32]);
        let states = vec![BuoyTickState {
            buoy_id: "NDBC-46026".into(),
            name: "San Francisco".into(),
            source_kind: BuoySourceKind::NoaaNdbc,
            lat: 37.75,
            lon: -122.83,
            root_hex: hex::encode(compute_buoy_root("NDBC-46026", 1700000000000, b"w=2.1")),
            current_fragment: TwoCharFragment::new('7', 'f').unwrap(),
            last_observed_at_ms: 1700000000000,
        }];
        let tree = BuoyMerkleTree::from_buoy_states(&states);
        let tide_frags = vec![compute_tide_event_fragment("gdelt", b"breaking-news-1", 12345)];
        let bio_frags = vec![compute_bio_heartbeat_fragment(
            &"a".repeat(64),
            FaceCheckEventKind::Birth,
            IdentityTier::KycIdVerified,
            "facecheck-evt-hash",
            1700000000000,
        )];
        let maritime_frags = vec![compute_maritime_drop_fragment(
            "LH-MXZLO",
            "MXZLO",
            MaritimeDropKind::CustomsClearance,
            "MMSI-345001234",
            "abcdef0123456789",
            1700000000000,
        )];
        let tide_hash = compute_tide_batch_hash(&tide_frags, &bio_frags, &maritime_frags);

        let pulse = signer.sign_pulse(
            1700000001,
            [0u8; 32],
            tree.root(),
            tide_hash,
            EntropyHealth::Healthy,
            tide_frags.len() as u32,
            bio_frags.len() as u32,
            maritime_frags.len() as u32,
        );
        verify_public_pulse(&pulse, &signer.public_key_hex()).unwrap();
        assert_eq!(pulse.spec_sha256, architect_v1_spec_sha256_hex());

        let mut tampered = pulse.clone();
        tampered.tick_unix_sec += 1;
        assert!(verify_public_pulse(&tampered, &signer.public_key_hex()).is_err());
    }

    #[test]
    fn place_probe_signing_and_verification_roundtrip() {
        let signer = BeaconSigner::from_seed([7u8; 32]);
        let pulse_hash = [0x55u8; 32];
        let (digest, frag, sig_hex) = signer.sign_place_probe(
            "place-gdl-01",
            "Guadalajara Hub",
            123456789,
            PresenceState::PhysicalAndDigital,
            1700000001,
            &pulse_hash,
        );
        assert_eq!(frag.as_str().len(), 2);
        let digest_hex = hex::encode(digest);
        verify_place_signature(&digest_hex, &sig_hex, &signer.public_key_hex()).unwrap();

        // Tampered hash fails
        let mut bad_digest = digest;
        bad_digest[0] ^= 0xff;
        assert!(verify_place_signature(&hex::encode(bad_digest), &sig_hex, &signer.public_key_hex()).is_err());

        // Tampered signature fails
        let mut bad_sig_bytes = hex::decode(&sig_hex).unwrap();
        bad_sig_bytes[0] ^= 0xff;
        assert!(verify_place_signature(&digest_hex, &hex::encode(bad_sig_bytes), &signer.public_key_hex()).is_err());
    }

    #[test]
    fn kraken_alert_and_ping_current_fragments_are_deterministic_and_sensitive() {
        let k1 = compute_kraken_alert_fragment(
            "kraken-001",
            KrakenKind::HoneypotTrip,
            "us-east",
            "deadbeef01",
            1700000000000,
        );
        let k2 = compute_kraken_alert_fragment(
            "kraken-001",
            KrakenKind::HoneypotTrip,
            "us-east",
            "deadbeef01",
            1700000000000,
        );
        let k3 = compute_kraken_alert_fragment(
            "kraken-001",
            KrakenKind::DdosSpike,
            "us-east",
            "deadbeef01",
            1700000000000,
        );
        assert_eq!(k1, k2);
        assert_eq!(k1.as_str().len(), 2);
        assert_ne!(
            (k1, KrakenKind::HoneypotTrip),
            (k3, KrakenKind::DdosSpike)
        );

        let p1 = compute_ping_current_fragment("ping-mx-1", "core-mesh", 18.4, true, 1700000000500);
        let p2 = compute_ping_current_fragment("ping-mx-1", "core-mesh", 18.4, true, 1700000000500);
        let p3 = compute_ping_current_fragment("ping-mx-1", "core-mesh", 18.4, false, 1700000000500);
        assert_eq!(p1, p2);
        assert_eq!(p1.as_str().len(), 2);
        assert_eq!(p3.as_str().len(), 2);
    }

    #[test]
    fn domain_hash_preimages_prevent_boundary_collisions_and_enforce_key_length() {
        let d_a = compute_ping_current_digest("a", "bc", 12.5, true, 1_700_000_000_000);
        let d_b = compute_ping_current_digest("ab", "c", 12.5, true, 1_700_000_000_000);
        assert_ne!(d_a, d_b, "length-prefixed ping current digests must differ");

        // Also find a deterministic timestamp where the 2-char fragments themselves differ
        let ts = (1_700_000_000_000_i64..1_700_000_000_200_i64)
            .find(|&t| {
                compute_ping_current_fragment("a", "bc", 12.5, true, t)
                    != compute_ping_current_fragment("ab", "c", 12.5, true, t)
            })
            .expect("distinct 2-char fragments exist across distinct digests");
        assert_ne!(
            compute_ping_current_fragment("a", "bc", 12.5, true, ts),
            compute_ping_current_fragment("ab", "c", 12.5, true, ts)
        );

        let err = verify_place_signature(&"00".repeat(32), &"00".repeat(64), "abcd").unwrap_err();
        assert!(matches!(
            err,
            CryptoError::InvalidKeyLength {
                expected: 32,
                actual: 2
            }
        ));
    }

    #[test]
    fn catalog_bytes_signing_and_verification_roundtrip_and_tamper_rejection() {
        let signer = BeaconSigner::from_seed([19u8; 32]);
        let other = BeaconSigner::from_seed([23u8; 32]);
        let payload = br#"{"catalog_version":"DTK_CATALOG:v1.0.0","world_id":"DTK-W01"}"#;

        let (cid_hex, sig_hex) = signer.sign_catalog_bytes(payload);
        assert_eq!(cid_hex.len(), 64);
        assert_eq!(sig_hex.len(), 128);

        let mut expected_hasher = blake3::Hasher::new();
        expected_hasher.update(b"DIGITALTERRAKEY:ARCH:v1:CATALOG_MANIFEST");
        expected_hasher.update(payload);
        assert_eq!(cid_hex, hex::encode(expected_hasher.finalize().as_bytes()));

        verify_catalog_bytes(payload, &cid_hex, &sig_hex, &signer.public_key_hex()).unwrap();

        // Tampered payload fails
        assert!(verify_catalog_bytes(
            br#"{"catalog_version":"DTK_CATALOG:v1.0.0","world_id":"DTK-W99"}"#,
            &cid_hex,
            &sig_hex,
            &signer.public_key_hex()
        )
        .is_err());

        // Tampered CID fails
        let mut bad_cid = cid_hex.clone();
        bad_cid.replace_range(0..1, if bad_cid.starts_with('0') { "1" } else { "0" });
        assert!(verify_catalog_bytes(payload, &bad_cid, &sig_hex, &signer.public_key_hex()).is_err());

        // Tampered signature fails
        let mut bad_sig = sig_hex.clone();
        bad_sig.replace_range(0..1, if bad_sig.starts_with('0') { "1" } else { "0" });
        assert!(verify_catalog_bytes(payload, &cid_hex, &bad_sig, &signer.public_key_hex()).is_err());

        // Wrong public key fails
        assert!(verify_catalog_bytes(payload, &cid_hex, &sig_hex, &other.public_key_hex()).is_err());

        // Non-canonical uppercase CID and malformed hex/lengths fail closed
        assert!(matches!(
            verify_catalog_bytes(payload, &cid_hex.to_uppercase(), &sig_hex, &signer.public_key_hex()),
            Err(CryptoError::CatalogHashMismatch)
        ));
        assert!(matches!(
            verify_catalog_bytes(payload, "abcd", &sig_hex, &signer.public_key_hex()),
            Err(CryptoError::CatalogHashMismatch)
        ));
        assert!(matches!(
            verify_catalog_bytes(payload, "zzzz", &sig_hex, &signer.public_key_hex()),
            Err(CryptoError::InvalidHex(_))
        ));
    }

    #[test]
    fn basin_merkle_tree_enforces_one_leaf_per_basin_per_tick() {
        let f1 = TwoCharFragment::new('1', 'a').unwrap();
        let f2 = TwoCharFragment::new('2', 'b').unwrap();
        let b1_first = BasinTickState {
            basin_id: "river:public-global".into(),
            display_name: "Global Public River".into(),
            kind: WaterBodyKind::River,
            approx_city: Some("Guadalajara".into()),
            approx_country: Some("MX".into()),
            approx_lat: Some(20.7),
            approx_lon: Some(-103.3),
            observed_hz: 1.0,
            expected_hz: 1.0,
            current_fragment: f1.clone(),
            leaf_hash_hex: hex::encode(compute_basin_leaf_digest("river:public-global", b"evt1", 1000)),
            last_event_at_ms: 1000,
        };
        let b1_dup = BasinTickState {
            observed_hz: 2.0,
            current_fragment: f2,
            leaf_hash_hex: hex::encode(compute_basin_leaf_digest("river:public-global", b"evt2", 1200)),
            last_event_at_ms: 1200,
            ..b1_first.clone()
        };
        let t_one = BasinMerkleTree::from_basin_states(std::slice::from_ref(&b1_dup));
        let t_dedup = BasinMerkleTree::from_basin_states(&[b1_first, b1_dup]);
        assert_eq!(
            t_one.root(),
            t_dedup.root(),
            "duplicate basin_id within one tick must collapse to 1 leaf"
        );
        assert_eq!(t_dedup.leaf_count(), 1);

        let empty = BasinMerkleTree::from_basin_states(&[]);
        assert_eq!(empty.leaf_count(), 0);
        assert_eq!(
            empty.root(),
            *blake3::hash(format!("{ARCHITECT_DOMAIN_PREFIX}:EMPTY_BASINS").as_bytes()).as_bytes()
        );
        assert_ne!(
            hash_basin_batch_mix([1u8; 32], &t_dedup.root()),
            hash_basin_batch_mix([1u8; 32], &empty.root())
        );
    }

    #[test]
    fn stateless_token_and_bio_receipt_sign_and_verify_fail_closed() {
        let signer = BeaconSigner::from_seed([91u8; 32]);
        let pk = signer.public_key_hex();
        let claims = StatelessTokenClaims {
            key_id: "k-stream-1".into(),
            client_name: "hydro-node".into(),
            basin_id: Some("lake:chapala".into()),
            scopes: vec!["mcp:push".into()],
            issued_at_sec: 1_796_600_000,
            expires_at_sec: Some(1_796_603_600),
        };
        let token = signer.mint_stateless_token(DTK_STREAM_TOKEN_PREFIX, &claims).unwrap();
        assert!(token.starts_with("dtk_stream_"));

        let (prefix, verified) = verify_stateless_token(&token, &pk, 1_796_600_100).unwrap();
        assert_eq!(prefix, "dtk_stream_");
        assert_eq!(verified, claims);
        assert!(verify_stateless_token(&token, &pk, 1_796_603_601).is_err(), "expired token must fail");
        let mut tampered = token.clone();
        let last = if tampered.ends_with('a') { 'b' } else { 'a' };
        tampered.pop();
        tampered.push(last);
        assert!(verify_stateless_token(&tampered, &pk, 1_796_600_100).is_err());

        let receipt = BioSnapshotReceipt {
            receipt_id: "rcpt-1".into(),
            fish_id: "a".repeat(64),
            event_kind: FaceCheckEventKind::Birth,
            identity_tier: IdentityTier::KycIdVerified,
            extracted_fragment: TwoCharFragment::new('4', 'c').unwrap(),
            tick_unix_sec: 1_796_600_010,
            pulse_hash: "b".repeat(64),
            occurred_at_ms: 1_796_600_010_000,
        };
        let mut signed = signer.sign_bio_receipt(&receipt).unwrap();
        assert!(verify_bio_receipt(&signed, &pk).is_ok());
        signed.receipt.occurred_at_ms += 1;
        assert!(verify_bio_receipt(&signed, &pk).is_err());

        let live_token = signer.mint_stateless_token(DTK_LIVE_TOKEN_PREFIX, &claims).unwrap();
        assert!(live_token.starts_with(DTK_LIVE_TOKEN_PREFIX));
        let (live_prefix, live_claims) =
            verify_stateless_token(&live_token, &pk, 1_796_600_100).unwrap();
        assert_eq!(live_prefix, DTK_LIVE_TOKEN_PREFIX);
        assert_eq!(live_claims, claims);

        let swapped_prefix = live_token.replacen(DTK_LIVE_TOKEN_PREFIX, DTK_STREAM_TOKEN_PREFIX, 1);
        assert!(verify_stateless_token(&swapped_prefix, &pk, 1_796_600_100).is_err());

        let other = BeaconSigner::from_seed([92u8; 32]);
        assert!(verify_stateless_token(&live_token, &other.public_key_hex(), 1_796_600_100).is_err());

        let pulse_end_frag = compute_bio_heartbeat_fragment(
            &"a".repeat(64),
            FaceCheckEventKind::PulseEnd,
            IdentityTier::KycIdVerified,
            "evt-end",
            1_796_600_020_000,
        );
        assert_eq!(pulse_end_frag.as_str().len(), 2);
    }
}
