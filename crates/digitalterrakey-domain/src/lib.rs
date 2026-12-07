pub mod architect;
pub mod beacon;
pub mod catalog;
pub mod entropy;
pub mod error;
pub mod maritime;
pub mod reef;
pub mod spatial;
pub mod threat;
pub mod tide;

pub use architect::*;
pub use beacon::*;
pub use catalog::*;
pub use entropy::*;
pub use error::*;
pub use maritime::*;
pub use reef::*;
pub use spatial::*;
pub use threat::*;
pub use tide::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn security_tier_maps_zoom_boundaries_accurately() {
        assert_eq!(SecurityTier::from_zoom(0.0).unwrap(), SecurityTier::T1Orbit);
        assert_eq!(SecurityTier::from_zoom(6.999).unwrap(), SecurityTier::T1Orbit);
        assert_eq!(SecurityTier::from_zoom(7.0).unwrap(), SecurityTier::T2Coastal);
        assert_eq!(SecurityTier::from_zoom(13.999).unwrap(), SecurityTier::T2Coastal);
        assert_eq!(SecurityTier::from_zoom(14.0).unwrap(), SecurityTier::T3Reef);
        assert_eq!(SecurityTier::from_zoom(19.999).unwrap(), SecurityTier::T3Reef);
        assert_eq!(SecurityTier::from_zoom(20.0).unwrap(), SecurityTier::T4FaceToFace);
        assert_eq!(SecurityTier::from_zoom(30.0).unwrap(), SecurityTier::T4FaceToFace);
        assert!(SecurityTier::from_zoom(-0.1).is_err());
        assert!(SecurityTier::from_zoom(30.01).is_err());
        assert!(SecurityTier::from_zoom(f64::NAN).is_err());
    }

    #[test]
    fn two_char_fragment_validates_digit_plus_alpha_and_canonical_index() {
        let f0 = TwoCharFragment::new('0', 'a').unwrap();
        assert_eq!(f0.as_str(), "0a");
        assert_eq!(f0.canonical_index(), 0);

        let f59 = TwoCharFragment::new('9', 'f').unwrap();
        assert_eq!(f59.as_str(), "9f");
        assert_eq!(f59.canonical_index(), 59);

        assert!(TwoCharFragment::new('a', '0').is_err());
        assert!(TwoCharFragment::new('5', 'g').is_err());
    }

    #[test]
    fn facecheck_pulse_rejects_unknown_pii_fields() {
        let with_pii = r#"{
            "fish_id": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            "event_kind": "birth",
            "event_hash": "abcdef0123456789",
            "occurred_at_ms": 1733480000000,
            "employee_name": "Jane Doe"
        }"#;
        let parsed: Result<FaceCheckPulse, _> = serde_json::from_str(with_pii);
        assert!(parsed.is_err(), "unknown PII fields must be rejected");
    }

    #[test]
    fn spatial_point_validates_lat_lon_zoom() {
        let p = SpatialPointZoom::new(20.6597, -103.3496, 26.5).unwrap();
        assert_eq!(p.security_tier(), SecurityTier::T4FaceToFace);
        assert!(SpatialPointZoom::new(91.0, 0.0, 5.0).is_err());
        assert!(SpatialPointZoom::new(0.0, -181.0, 5.0).is_err());
    }

    #[test]
    fn architect_manifest_is_embedded_non_empty() {
        assert_eq!(ARCHITECT_VERSION, "ARCHITECT:v1.0.0");
        assert!(ARCHITECT_V1_MANIFEST_BYTES.len() > 200);
    }

    #[test]
    fn fish_winner_precedence_master_always_wins_else_oldest_prevails() {
        let a = "a".repeat(64);
        let b = "b".repeat(64);

        // Master younger beats non-master older
        let (w1, l1, r1) = resolve_fish_winner(
            (a.as_str(), false, 1_000),
            (b.as_str(), true, 9_000),
        );
        assert_eq!(w1, b);
        assert_eq!(l1, a);
        assert_eq!(r1, FishWinReason::MasterPrecedence);

        // Both non-master -> oldest (smallest born_at_ms) wins
        let (w2, l2, r2) = resolve_fish_winner(
            (a.as_str(), false, 2_000),
            (b.as_str(), false, 1_500),
        );
        assert_eq!(w2, b);
        assert_eq!(l2, a);
        assert_eq!(r2, FishWinReason::AgePrecedence);

        // Both master -> oldest (smallest born_at_ms) wins
        let (w3, _, r3) = resolve_fish_winner(
            (a.as_str(), true, 1_000),
            (b.as_str(), true, 5_000),
        );
        assert_eq!(w3, a);
        assert_eq!(r3, FishWinReason::AgePrecedence);
    }

    #[test]
    fn vessel_dock_payload_rejects_unknown_confidential_customs_fields() {
        let confidential = r#"{
            "vessel_ref": "MMSI-345001234",
            "drop_kind": "customs_clearance",
            "payload_digest_hex": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            "importer_tax_id": "RFC123456789"
        }"#;
        let parsed: Result<VesselDockPayload, _> = serde_json::from_str(confidential);
        assert!(parsed.is_err(), "unknown commercial/customs PII fields must be rejected");
    }
}
