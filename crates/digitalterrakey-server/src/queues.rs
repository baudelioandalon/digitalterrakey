use digitalterrakey_domain::BasinPulseInput;
use digitalterrakey_ingestors::IngestMessage;
use std::collections::HashMap;
use std::fmt;
use tokio::sync::mpsc;

pub const PHYSICAL_QUEUE_CAPACITY: usize = 4096;
pub const VERIFIED_QUEUE_CAPACITY: usize = 1024;
pub const PUBLIC_MCP_QUEUE_CAPACITY: usize = 512;

pub const MAX_BUCKET_KEYS: usize = 8192;
pub const DEFAULT_BURST_CAPACITY: f64 = 10.0;
pub const DEFAULT_REFILL_PER_SEC: f64 = 2.0;

#[derive(Debug, Clone)]
pub enum QueueIngestItem {
    Ingest(IngestMessage),
    BasinPulse(BasinPulseInput),
}

impl From<IngestMessage> for QueueIngestItem {
    fn from(msg: IngestMessage) -> Self {
        Self::Ingest(msg)
    }
}

impl From<BasinPulseInput> for QueueIngestItem {
    fn from(pulse: BasinPulseInput) -> Self {
        Self::BasinPulse(pulse)
    }
}

pub type PriorityMessage = QueueIngestItem;

/// Isolated sender handles for the 3 priority ingest lanes (`physical`, `verified`, `public_mcp`).
#[derive(Debug, Clone)]
pub struct PriorityIngestQueues {
    pub physical_tx: mpsc::Sender<IngestMessage>,
    pub verified_tx: mpsc::Sender<PriorityMessage>,
    pub public_mcp_tx: mpsc::Sender<PriorityMessage>,
}

/// Matching receiver handles for the 3 isolated priority ingest lanes.
pub struct PriorityIngestReceivers {
    pub physical_rx: mpsc::Receiver<IngestMessage>,
    pub verified_rx: mpsc::Receiver<PriorityMessage>,
    pub public_mcp_rx: mpsc::Receiver<PriorityMessage>,
}

impl PriorityIngestQueues {
    /// Creates 3 isolated bounded MPSC channels (`physical`: 4096, `verified`: 1024, `public_mcp`: 512).
    pub fn new() -> (Self, PriorityIngestReceivers) {
        let (physical_tx, physical_rx) = mpsc::channel(PHYSICAL_QUEUE_CAPACITY);
        let (verified_tx, verified_rx) = mpsc::channel(VERIFIED_QUEUE_CAPACITY);
        let (public_mcp_tx, public_mcp_rx) = mpsc::channel(PUBLIC_MCP_QUEUE_CAPACITY);
        (
            Self {
                physical_tx,
                verified_tx,
                public_mcp_tx,
            },
            PriorityIngestReceivers {
                physical_rx,
                verified_rx,
                public_mcp_rx,
            },
        )
    }
}

#[derive(Debug, Clone)]
struct TokenBucketEntry {
    tokens: f64,
    last_refill_ms: i64,
    last_seen_seq: u64,
}

/// Bounded in-RAM token bucket keyed by rotating `ip_window_hash` (never raw IP addresses).
#[derive(Clone)]
pub struct RamIpTokenBucket {
    capacity: f64,
    refill_per_sec: f64,
    max_keys: usize,
    buckets: HashMap<String, TokenBucketEntry>,
    seq: u64,
}

impl fmt::Debug for RamIpTokenBucket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RamIpTokenBucket")
            .field("capacity", &self.capacity)
            .field("refill_per_sec", &self.refill_per_sec)
            .field("max_keys", &self.max_keys)
            .field("active_keys", &self.buckets.len())
            .finish()
    }
}

impl Default for RamIpTokenBucket {
    fn default() -> Self {
        Self::new()
    }
}

impl RamIpTokenBucket {
    /// Creates a rate limiter with burst capacity `10.0`, refill rate `2.0/s`, and `MAX_BUCKET_KEYS = 8192`.
    pub fn new() -> Self {
        Self {
            capacity: DEFAULT_BURST_CAPACITY,
            refill_per_sec: DEFAULT_REFILL_PER_SEC,
            max_keys: MAX_BUCKET_KEYS,
            buckets: HashMap::new(),
            seq: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.buckets.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buckets.is_empty()
    }

    /// Consumes 1 token for `ip_window_hash` at `now_ms`, returning `false` when rate-limited.
    pub fn allow(&mut self, ip_window_hash: &str, now_ms: i64) -> bool {
        if self.max_keys == 0 || self.capacity < 1.0 {
            return false;
        }
        self.seq = self.seq.wrapping_add(1);
        let seq = self.seq;

        if let Some(entry) = self.buckets.get_mut(ip_window_hash) {
            let elapsed_ms = now_ms.saturating_sub(entry.last_refill_ms).max(0) as f64;
            let replenished = (elapsed_ms / 1000.0) * self.refill_per_sec;
            entry.tokens = (entry.tokens + replenished).min(self.capacity);
            if now_ms > entry.last_refill_ms {
                entry.last_refill_ms = now_ms;
            }
            entry.last_seen_seq = seq;

            if entry.tokens >= 1.0 {
                entry.tokens -= 1.0;
                true
            } else {
                false
            }
        } else {
            if self.buckets.len() >= self.max_keys {
                if let Some(oldest_key) = self
                    .buckets
                    .iter()
                    .min_by_key(|(_, entry)| (entry.last_refill_ms, entry.last_seen_seq))
                    .map(|(k, _)| k.clone())
                {
                    self.buckets.remove(&oldest_key);
                }
            }
            self.buckets.insert(
                ip_window_hash.to_string(),
                TokenBucketEntry {
                    tokens: self.capacity - 1.0,
                    last_refill_ms: now_ms,
                    last_seen_seq: seq,
                },
            );
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use digitalterrakey_domain::{TwoCharFragment, WaterBodyKind};

    #[test]
    fn ram_ip_token_bucket_rate_limits_bursts_refills_and_caps_memory() {
        let mut bucket = RamIpTokenBucket::new();
        let key = "hash-client-a";
        let t0 = 1_700_000_000_000_i64;

        // Burst of 10 succeeds
        for i in 0..10 {
            assert!(
                bucket.allow(key, t0),
                "request {i} within initial burst of 10 should be allowed"
            );
        }
        // 11th request at same timestamp is rejected
        assert!(
            !bucket.allow(key, t0),
            "11th burst request must be rate limited"
        );

        // After 1000ms at 2.0 tokens/sec, 2 tokens refill
        let t1 = t0 + 1_000;
        assert!(bucket.allow(key, t1), "first refilled token after 1s");
        assert!(bucket.allow(key, t1), "second refilled token after 1s");
        assert!(
            !bucket.allow(key, t1),
            "third request after 1s should be rejected once 2 refilled tokens are spent"
        );

        // Memory bound: inserting more than MAX_BUCKET_KEYS unique hashes never exceeds MAX_BUCKET_KEYS
        for i in 0..(MAX_BUCKET_KEYS + 500) {
            let k = format!("ip-hash-{i}");
            assert!(bucket.allow(&k, t1 + (i as i64)));
            assert!(
                bucket.len() <= MAX_BUCKET_KEYS,
                "bucket key count {} exceeded MAX_BUCKET_KEYS {}",
                bucket.len(),
                MAX_BUCKET_KEYS
            );
        }
        assert_eq!(bucket.len(), MAX_BUCKET_KEYS);
    }

    #[test]
    fn priority_ingest_queues_isolate_capacities_and_wrap_messages() {
        let (queues, _receivers) = PriorityIngestQueues::new();
        assert_eq!(queues.physical_tx.max_capacity(), PHYSICAL_QUEUE_CAPACITY);
        assert_eq!(queues.verified_tx.max_capacity(), VERIFIED_QUEUE_CAPACITY);
        assert_eq!(queues.public_mcp_tx.max_capacity(), PUBLIC_MCP_QUEUE_CAPACITY);

        let pulse = BasinPulseInput {
            basin_id: "river:public-global".into(),
            display_name: "Public Global Digital River".into(),
            kind: WaterBodyKind::River,
            expected_hz: 1.0,
            approx_city: None,
            approx_country: None,
            approx_lat: None,
            approx_lon: None,
            leaf_digest: [0x11_u8; 32],
            fragment: TwoCharFragment::new('3', 'b').unwrap(),
            occurred_at_ms: 1_700_000_000_000,
        };
        let item: PriorityMessage = pulse.into();
        assert!(matches!(item, QueueIngestItem::BasinPulse(_)));
    }
}
