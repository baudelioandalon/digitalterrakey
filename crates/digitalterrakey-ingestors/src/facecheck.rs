use digitalterrakey_crypto::compute_bio_heartbeat_fragment;
use digitalterrakey_domain::{BioPulseTickEvent, FaceCheckPulse};
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::collections::{HashMap, VecDeque};
use subtle::ConstantTimeEq;

type HmacSha256 = Hmac<Sha256>;
const REPLAY_WINDOW_SECS: i64 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaceCheckRejectReason {
    InvalidSignature,
    ReplayDetected,
    PrivacyViolation,
}

pub struct FaceCheckVerifier {
    secrets: HashMap<String, String>,
    seen_hashes: HashMap<String, i64>,
    seen_order: VecDeque<(String, i64)>,
}

impl FaceCheckVerifier {
    pub fn new(secrets: HashMap<String, String>) -> Self {
        Self {
            secrets,
            seen_hashes: HashMap::new(),
            seen_order: VecDeque::new(),
        }
    }

    pub fn verify_and_extract(
        &mut self,
        key_id: &str,
        timestamp_sec: i64,
        signature_hex: &str,
        raw_body: &[u8],
        now_sec: i64,
    ) -> Result<BioPulseTickEvent, FaceCheckRejectReason> {
        let secret = self
            .secrets
            .get(key_id)
            .ok_or(FaceCheckRejectReason::InvalidSignature)?;

        let provided_sig =
            hex::decode(signature_hex).map_err(|_| FaceCheckRejectReason::InvalidSignature)?;
        let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
            .map_err(|_| FaceCheckRejectReason::InvalidSignature)?;
        mac.update(timestamp_sec.to_string().as_bytes());
        mac.update(b".");
        mac.update(raw_body);
        let expected_sig = mac.finalize().into_bytes();

        if provided_sig.len() != expected_sig.len()
            || !bool::from(provided_sig.ct_eq(&expected_sig[..]))
        {
            return Err(FaceCheckRejectReason::InvalidSignature);
        }

        if (now_sec - timestamp_sec).abs() > REPLAY_WINDOW_SECS {
            return Err(FaceCheckRejectReason::ReplayDetected);
        }

        let pulse: FaceCheckPulse =
            serde_json::from_slice(raw_body).map_err(|_| FaceCheckRejectReason::PrivacyViolation)?;
        pulse
            .validate_privacy()
            .map_err(|_| FaceCheckRejectReason::PrivacyViolation)?;

        // Purge expired anti-replay entries
        while let Some((old_hash, ts)) = self.seen_order.front() {
            if now_sec - *ts > REPLAY_WINDOW_SECS * 2 {
                let h = old_hash.clone();
                self.seen_order.pop_front();
                self.seen_hashes.remove(&h);
            } else {
                break;
            }
        }
        if self.seen_hashes.contains_key(&pulse.event_hash) {
            return Err(FaceCheckRejectReason::ReplayDetected);
        }
        self.seen_hashes.insert(pulse.event_hash.clone(), now_sec);
        self.seen_order.push_back((pulse.event_hash.clone(), now_sec));

        let fragment = compute_bio_heartbeat_fragment(
            &pulse.fish_id,
            pulse.event_kind,
            pulse.identity_tier,
            &pulse.event_hash,
            pulse.occurred_at_ms,
        );

        Ok(BioPulseTickEvent {
            fish_id: pulse.fish_id,
            event_kind: pulse.event_kind,
            identity_tier: pulse.identity_tier,
            is_master: pulse.is_master,
            consumed_fish_id: pulse.consumed_fish_id,
            peer_is_master: pulse.peer_is_master,
            peer_born_at_ms: pulse.peer_born_at_ms,
            fragment,
            coarse_region: pulse.coarse_region,
            occurred_at_ms: pulse.occurred_at_ms,
        })
    }
}
