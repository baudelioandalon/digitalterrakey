use digitalterrakey_domain::{
    FaceCheckEventKind, IdentityTier, KrakenKind, MaritimeDropKind, TwoCharFragment,
    ARCHITECT_DOMAIN_PREFIX, ARCHITECT_V1_MANIFEST_BYTES,
};
use sha2::{Digest as Sha2Digest, Sha256};
use sha3::Sha3_256;

pub fn compute_spec_sha256(bytes: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher.finalize().into()
}

pub fn architect_v1_spec_sha256() -> [u8; 32] {
    compute_spec_sha256(ARCHITECT_V1_MANIFEST_BYTES)
}

pub fn architect_v1_spec_sha256_hex() -> String {
    hex::encode(architect_v1_spec_sha256())
}

pub fn extract_two_char_from_digest(digest: &[u8; 32]) -> TwoCharFragment {
    let hex_str = hex::encode(digest);
    let digit = hex_str
        .chars()
        .find(|c| c.is_ascii_digit())
        .unwrap_or_else(|| char::from(b'0' + (digest[0] % 10)));
    let alpha = hex_str
        .chars()
        .find(|c| matches!(c, 'a'..='f'))
        .unwrap_or_else(|| char::from(b"abcdef"[(digest[1] % 6) as usize]));
    TwoCharFragment::new(digit, alpha).expect("guaranteed valid two-char fragment")
}

pub fn compute_buoy_root(buoy_id: &str, observed_at_ms: i64, raw_telemetry: &[u8]) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(ARCHITECT_DOMAIN_PREFIX.as_bytes());
    hasher.update(b":BUOY_ROOT");
    hasher.update(&(buoy_id.len() as u32).to_be_bytes());
    hasher.update(buoy_id.as_bytes());
    hasher.update(&observed_at_ms.to_be_bytes());
    hasher.update(&(raw_telemetry.len() as u64).to_be_bytes());
    hasher.update(raw_telemetry);
    *hasher.finalize().as_bytes()
}

pub fn compute_tide_event_fragment(
    source_id: &str,
    event_bytes: &[u8],
    fetched_at_ns: u64,
) -> TwoCharFragment {
    let mut hasher = Sha3_256::new();
    hasher.update(ARCHITECT_DOMAIN_PREFIX.as_bytes());
    hasher.update(b":TIDE_EVENT");
    hasher.update((source_id.len() as u32).to_be_bytes());
    hasher.update(source_id.as_bytes());
    hasher.update((event_bytes.len() as u64).to_be_bytes());
    hasher.update(event_bytes);
    hasher.update(fetched_at_ns.to_be_bytes());
    let digest: [u8; 32] = hasher.finalize().into();
    extract_two_char_from_digest(&digest)
}

pub fn compute_bio_heartbeat_fragment(
    fish_id: &str,
    kind: FaceCheckEventKind,
    identity_tier: IdentityTier,
    event_hash: &str,
    occurred_at_ms: i64,
) -> TwoCharFragment {
    let kind_tag: &[u8] = match kind {
        FaceCheckEventKind::Birth => b"birth",
        FaceCheckEventKind::Heartbeat => b"heartbeat",
        FaceCheckEventKind::Consume => b"consume",
        FaceCheckEventKind::PulseEnd => b"pulse_end",
    };
    let tier_tag: &[u8] = match identity_tier {
        IdentityTier::Unverified => b"unverified",
        IdentityTier::BiometricOnly => b"biometric_only",
        IdentityTier::KycIdVerified => b"kyc_id_verified",
    };
    let mut hasher = Sha3_256::new();
    hasher.update(ARCHITECT_DOMAIN_PREFIX.as_bytes());
    hasher.update(b":BIO_HEARTBEAT");
    hasher.update((fish_id.len() as u32).to_be_bytes());
    hasher.update(fish_id.as_bytes());
    hasher.update((kind_tag.len() as u32).to_be_bytes());
    hasher.update(kind_tag);
    hasher.update((tier_tag.len() as u32).to_be_bytes());
    hasher.update(tier_tag);
    hasher.update((event_hash.len() as u32).to_be_bytes());
    hasher.update(event_hash.as_bytes());
    hasher.update(occurred_at_ms.to_be_bytes());
    let digest: [u8; 32] = hasher.finalize().into();
    extract_two_char_from_digest(&digest)
}

pub fn compute_maritime_drop_fragment(
    lighthouse_id: &str,
    port_unlocode: &str,
    drop_kind: MaritimeDropKind,
    vessel_ref: &str,
    payload_digest_hex: &str,
    docked_at_ms: i64,
) -> TwoCharFragment {
    let kind_tag: &[u8] = match drop_kind {
        MaritimeDropKind::VesselArrival => b"vessel_arrival",
        MaritimeDropKind::AisPosition => b"ais_position",
        MaritimeDropKind::CustomsClearance => b"customs_clearance",
        MaritimeDropKind::PortManifest => b"port_manifest",
    };
    let mut hasher = Sha3_256::new();
    hasher.update(ARCHITECT_DOMAIN_PREFIX.as_bytes());
    hasher.update(b":MARITIME_DROP");
    hasher.update((lighthouse_id.len() as u32).to_be_bytes());
    hasher.update(lighthouse_id.as_bytes());
    hasher.update((port_unlocode.len() as u32).to_be_bytes());
    hasher.update(port_unlocode.as_bytes());
    hasher.update((kind_tag.len() as u32).to_be_bytes());
    hasher.update(kind_tag);
    hasher.update((vessel_ref.len() as u32).to_be_bytes());
    hasher.update(vessel_ref.as_bytes());
    hasher.update((payload_digest_hex.len() as u32).to_be_bytes());
    hasher.update(payload_digest_hex.as_bytes());
    hasher.update(docked_at_ms.to_be_bytes());
    let digest: [u8; 32] = hasher.finalize().into();
    extract_two_char_from_digest(&digest)
}

pub fn compute_kraken_alert_fragment(
    alert_id: &str,
    kind: KrakenKind,
    region_name: &str,
    payload_digest_hex: &str,
    detected_at_ms: i64,
) -> TwoCharFragment {
    let kind_tag: &[u8] = match kind {
        KrakenKind::HoneypotTrip => b"honeypot_trip",
        KrakenKind::InternetOutage => b"internet_outage",
        KrakenKind::DdosSpike => b"ddos_spike",
        KrakenKind::SimulatedKraken => b"simulated_kraken",
    };
    let mut hasher = Sha3_256::new();
    hasher.update(ARCHITECT_DOMAIN_PREFIX.as_bytes());
    hasher.update(b":KRAKEN_ALERT");
    hasher.update((alert_id.len() as u32).to_be_bytes());
    hasher.update(alert_id.as_bytes());
    hasher.update((kind_tag.len() as u32).to_be_bytes());
    hasher.update(kind_tag);
    hasher.update((region_name.len() as u32).to_be_bytes());
    hasher.update(region_name.as_bytes());
    hasher.update((payload_digest_hex.len() as u32).to_be_bytes());
    hasher.update(payload_digest_hex.as_bytes());
    hasher.update(detected_at_ms.to_be_bytes());
    let digest: [u8; 32] = hasher.finalize().into();
    extract_two_char_from_digest(&digest)
}

pub fn compute_ping_current_digest(
    target_id: &str,
    org_group: &str,
    rtt_ms: f64,
    is_up: bool,
    probed_at_ms: i64,
) -> [u8; 32] {
    let mut hasher = Sha3_256::new();
    hasher.update(ARCHITECT_DOMAIN_PREFIX.as_bytes());
    hasher.update(b":PING_CURRENT");
    hasher.update((target_id.len() as u32).to_be_bytes());
    hasher.update(target_id.as_bytes());
    hasher.update((org_group.len() as u32).to_be_bytes());
    hasher.update(org_group.as_bytes());
    hasher.update(rtt_ms.to_bits().to_be_bytes());
    hasher.update([u8::from(is_up)]);
    hasher.update(probed_at_ms.to_be_bytes());
    hasher.finalize().into()
}

pub fn compute_ping_current_fragment(
    target_id: &str,
    org_group: &str,
    rtt_ms: f64,
    is_up: bool,
    probed_at_ms: i64,
) -> TwoCharFragment {
    let digest = compute_ping_current_digest(target_id, org_group, rtt_ms, is_up, probed_at_ms);
    extract_two_char_from_digest(&digest)
}

pub fn compute_basin_leaf_digest(
    basin_id: &str,
    payload_hash: &[u8],
    occurred_at_ms: i64,
) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(ARCHITECT_DOMAIN_PREFIX.as_bytes());
    hasher.update(b":BASIN_PULSE");
    hasher.update(&(basin_id.len() as u32).to_be_bytes());
    hasher.update(basin_id.as_bytes());
    hasher.update(&(payload_hash.len() as u64).to_be_bytes());
    hasher.update(payload_hash);
    hasher.update(&occurred_at_ms.to_be_bytes());
    *hasher.finalize().as_bytes()
}

pub fn compute_tide_batch_hash(
    tide_fragments: &[TwoCharFragment],
    bio_fragments: &[TwoCharFragment],
    maritime_fragments: &[TwoCharFragment],
) -> [u8; 32] {
    let mut hasher = Sha3_256::new();
    hasher.update(ARCHITECT_DOMAIN_PREFIX.as_bytes());
    hasher.update(b":TIDE_BATCH");
    hasher.update((tide_fragments.len() as u32).to_be_bytes());
    for f in tide_fragments {
        hasher.update(f.as_str().as_bytes());
    }
    hasher.update((bio_fragments.len() as u32).to_be_bytes());
    for f in bio_fragments {
        hasher.update(f.as_str().as_bytes());
    }
    hasher.update((maritime_fragments.len() as u32).to_be_bytes());
    for f in maritime_fragments {
        hasher.update(f.as_str().as_bytes());
    }
    hasher.finalize().into()
}
