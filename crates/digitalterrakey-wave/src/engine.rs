use crate::{encode_quadkey, haversine_km};
use digitalterrakey_crypto::{
    compute_buoy_root, compute_tide_batch_hash, extract_two_char_from_digest,
};
use digitalterrakey_domain::{
    BasinPulseInput, BasinTickState, BioPulseTickEvent, BuoyOrigin, BuoySourceKind, BuoyTelemetry,
    BuoyTickState, EntropyHealth, KrakenAlert, LighthouseDropEvent, SpatialPointZoom, TideEvent,
    TwoCharFragment, WaterBodyKind, WaveFront, ARCHITECT_DOMAIN_PREFIX,
};
use sha3::{Digest, Sha3_256};
use std::collections::{BTreeMap, HashSet, VecDeque};

const WAVE_SPEED_KM_S: f64 = 1500.0;
const WAVE_BANDWIDTH_KM: f64 = 900.0;
const WAVE_LIFETIME_SEC: i64 = 12;
const RING_WINDOW_SEC: i64 = 60;
const RING_MAX_ITEMS: usize = 4096;
const BUOY_FRESH_MS: i64 = 30 * 60 * 1000;
const HALT_TIMEOUT_SEC: i64 = 120;
pub const MAX_DYNAMIC_BUOYS: usize = 2048;
pub const MAX_ACTIVE_BASINS: usize = 512;
const BASIN_IDLE_RETENTION_MS: i64 = 300_000;
const BASIN_RATE_WINDOW_MS: i64 = 60_000;
const BASIN_TIMESTAMPS_MAX: usize = 4096;

fn initial_buoy_state(origin: BuoyOrigin) -> BuoyTickState {
    let init_root = compute_buoy_root(&origin.buoy_id, 0, origin.name.as_bytes());
    let frag = extract_two_char_from_digest(&init_root);
    BuoyTickState {
        buoy_id: origin.buoy_id,
        name: origin.name,
        source_kind: origin.source_kind,
        lat: origin.lat,
        lon: origin.lon,
        root_hex: hex::encode(init_root),
        current_fragment: frag,
        last_observed_at_ms: 0,
    }
}

#[derive(Debug, Clone)]
struct TimedFragment {
    tick_unix_sec: i64,
    fragment: TwoCharFragment,
}

#[derive(Debug, Clone)]
struct ActiveBasinRuntime {
    basin_id: String,
    display_name: String,
    kind: WaterBodyKind,
    expected_hz: f64,
    approx_city: Option<String>,
    approx_country: Option<String>,
    approx_lat: Option<f64>,
    approx_lon: Option<f64>,
    event_timestamps_ms: VecDeque<i64>,
    last_event_at_ms: i64,
    pending_count: usize,
    pending_chain_hash: [u8; 32],
    last_tick_leaf_hash_hex: String,
    current_fragment: TwoCharFragment,
    observed_hz: f64,
}

#[derive(Debug, Clone)]
pub struct TickOutput {
    pub tick_unix_sec: i64,
    pub buoys: Vec<BuoyTickState>,
    pub basins: Vec<BasinTickState>,
    pub active_waves: Vec<WaveFront>,
    pub bio_events: Vec<BioPulseTickEvent>,
    pub maritime_events: Vec<LighthouseDropEvent>,
    pub kraken_alerts: Vec<KrakenAlert>,
    pub tide_batch_hash: [u8; 32],
    pub tide_count: u32,
    pub bio_count: u32,
    pub maritime_count: u32,
    pub health_status: EntropyHealth,
}

pub struct WaveEngine {
    buoys: BTreeMap<String, BuoyTickState>,
    seeded_buoy_ids: HashSet<String>,
    basins: BTreeMap<String, ActiveBasinRuntime>,
    pending_tide: Vec<TideEvent>,
    pending_bio: Vec<BioPulseTickEvent>,
    pending_maritime: Vec<LighthouseDropEvent>,
    pending_kraken: Vec<KrakenAlert>,
    tide_ring: VecDeque<TimedFragment>,
    recent_bio: VecDeque<(i64, BioPulseTickEvent)>,
    active_waves: Vec<WaveFront>,
    os_rng_ok: bool,
    started_tick: Option<i64>,
    last_any_input_tick: Option<i64>,
    last_tick: i64,
    last_health: EntropyHealth,
}

impl WaveEngine {
    pub fn new(origins: Vec<BuoyOrigin>) -> Self {
        let mut buoys = BTreeMap::new();
        let mut seeded_buoy_ids = HashSet::new();
        for o in origins {
            seeded_buoy_ids.insert(o.buoy_id.clone());
            buoys.insert(o.buoy_id.clone(), initial_buoy_state(o));
        }
        Self {
            buoys,
            seeded_buoy_ids,
            basins: BTreeMap::new(),
            pending_tide: Vec::new(),
            pending_bio: Vec::new(),
            pending_maritime: Vec::new(),
            pending_kraken: Vec::new(),
            tide_ring: VecDeque::with_capacity(RING_MAX_ITEMS),
            recent_bio: VecDeque::with_capacity(512),
            active_waves: Vec::new(),
            os_rng_ok: true,
            started_tick: None,
            last_any_input_tick: None,
            last_tick: 0,
            last_health: EntropyHealth::Degraded,
        }
    }

    pub fn set_os_rng_ok(&mut self, ok: bool) {
        self.os_rng_ok = ok;
    }

    pub fn upsert_buoy_telemetry(&mut self, telemetry: BuoyTelemetry) {
        let Some(state) = self.buoys.get_mut(&telemetry.buoy_id) else {
            return;
        };
        if telemetry.observed_at_ms < state.last_observed_at_ms {
            return;
        }
        let root = compute_buoy_root(
            &telemetry.buoy_id,
            telemetry.observed_at_ms,
            &telemetry.raw_payload_bytes,
        );
        state.root_hex = hex::encode(root);
        state.last_observed_at_ms = telemetry.observed_at_ms;
        let input_tick = telemetry.observed_at_ms / 1000;
        self.last_any_input_tick = Some(
            self.last_any_input_tick
                .map_or(input_tick, |prev| prev.max(input_tick)),
        );
    }

    fn prune_expired_dynamic_usgs(&mut self, reference_ms: i64) {
        self.buoys.retain(|id, b| {
            self.seeded_buoy_ids.contains(id)
                || b.source_kind != BuoySourceKind::UsgsSeismic
                || b.last_observed_at_ms <= 0
                || reference_ms.saturating_sub(b.last_observed_at_ms) <= BUOY_FRESH_MS
        });
    }

    fn evict_for_new_buoy_if_full(&mut self, incoming_observed_at_ms: i64) -> bool {
        if self.buoys.len() < MAX_DYNAMIC_BUOYS {
            return true;
        }
        let reference_ms = incoming_observed_at_ms.max(self.last_tick.saturating_mul(1000));
        let usgs_candidate = self
            .buoys
            .iter()
            .filter(|(id, b)| {
                !self.seeded_buoy_ids.contains(*id)
                    && b.source_kind == BuoySourceKind::UsgsSeismic
                    && b.last_observed_at_ms < incoming_observed_at_ms
            })
            .min_by(|(id_a, a), (id_b, b)| {
                a.last_observed_at_ms
                    .cmp(&b.last_observed_at_ms)
                    .then_with(|| id_a.cmp(id_b))
            })
            .map(|(id, _)| id.clone());

        if let Some(evict_id) = usgs_candidate {
            self.buoys.remove(&evict_id);
            return self.buoys.len() < MAX_DYNAMIC_BUOYS;
        }

        let expired_candidate = self
            .buoys
            .iter()
            .filter(|(id, b)| {
                !self.seeded_buoy_ids.contains(*id)
                    && b.last_observed_at_ms > 0
                    && b.last_observed_at_ms < incoming_observed_at_ms
                    && reference_ms.saturating_sub(b.last_observed_at_ms) > BUOY_FRESH_MS
            })
            .min_by(|(id_a, a), (id_b, b)| {
                a.last_observed_at_ms
                    .cmp(&b.last_observed_at_ms)
                    .then_with(|| id_a.cmp(id_b))
            })
            .map(|(id, _)| id.clone());

        if let Some(evict_id) = expired_candidate {
            self.buoys.remove(&evict_id);
        }
        self.buoys.len() < MAX_DYNAMIC_BUOYS
    }

    pub fn register_or_update_buoy(&mut self, origin: BuoyOrigin, telemetry: BuoyTelemetry) -> bool {
        if origin.buoy_id.trim().is_empty() || origin.buoy_id != telemetry.buoy_id {
            return false;
        }
        if !origin.lat.is_finite()
            || !(-90.0..=90.0).contains(&origin.lat)
            || !origin.lon.is_finite()
            || !(-180.0..=180.0).contains(&origin.lon)
        {
            return false;
        }
        if telemetry.observed_at_ms <= 0 {
            return false;
        }
        if let Some(existing) = self.buoys.get(&origin.buoy_id) {
            if telemetry.observed_at_ms <= existing.last_observed_at_ms {
                return false;
            }
        } else {
            self.prune_expired_dynamic_usgs(telemetry.observed_at_ms);
            if !self.evict_for_new_buoy_if_full(telemetry.observed_at_ms) {
                return false;
            }
            self.buoys
                .insert(origin.buoy_id.clone(), initial_buoy_state(origin));
        }
        self.upsert_buoy_telemetry(telemetry);
        true
    }

    pub fn push_tide_event(&mut self, event: TideEvent) {
        if self.pending_tide.len() >= RING_MAX_ITEMS {
            self.pending_tide.remove(0);
        }
        self.pending_tide.push(event);
    }

    pub fn push_bio_event(&mut self, event: BioPulseTickEvent) {
        if self.pending_bio.len() >= 1024 {
            self.pending_bio.remove(0);
        }
        self.pending_bio.push(event);
    }

    pub fn push_maritime_event(&mut self, event: LighthouseDropEvent) {
        if self.pending_maritime.len() >= 1024 {
            self.pending_maritime.remove(0);
        }
        self.pending_maritime.push(event);
    }

    pub fn push_kraken_alert(&mut self, alert: KrakenAlert) {
        if self.pending_kraken.len() >= 256 {
            self.pending_kraken.remove(0);
        }
        self.pending_kraken.push(alert);
    }

    fn prune_expired_basins(&mut self, reference_ms: i64) {
        self.basins.retain(|_, b| {
            b.pending_count > 0
                || reference_ms.saturating_sub(b.last_event_at_ms) <= BASIN_IDLE_RETENTION_MS
        });
    }

    /// Records a pulse for a `River` or `Lake` basin in RAM.
    ///
    /// Multiple pulses for the same `basin_id` within one tick fold deterministically into a
    /// single aggregated hash chain so each basin emits at most 1 leaf per tick.
    pub fn push_basin_pulse(&mut self, input: BasinPulseInput) {
        let basin_id = input.basin_id.trim();
        if basin_id.is_empty() || input.occurred_at_ms < 0 {
            return;
        }
        let now_ms = if self.last_tick > 0 {
            input.occurred_at_ms.min(
                self.last_tick
                    .saturating_mul(1000)
                    .saturating_add(BASIN_RATE_WINDOW_MS),
            )
        } else {
            input.occurred_at_ms
        };
        if !self.basins.contains_key(basin_id) {
            let reference_ms = now_ms.max(self.last_tick.saturating_mul(1000));
            self.prune_expired_basins(reference_ms);
            if self.basins.len() >= MAX_ACTIVE_BASINS {
                if let Some(evict_id) = self
                    .basins
                    .iter()
                    .min_by(|(id_a, a), (id_b, b)| {
                        a.last_event_at_ms
                            .cmp(&b.last_event_at_ms)
                            .then_with(|| id_a.cmp(id_b))
                    })
                    .map(|(id, _)| id.clone())
                {
                    self.basins.remove(&evict_id);
                }
            }
            let safe_expected_hz = if input.expected_hz.is_finite() && input.expected_hz > 0.0 {
                input.expected_hz
            } else {
                1.0
            };
            let safe_lat = input
                .approx_lat
                .filter(|v| v.is_finite() && (-90.0..=90.0).contains(v));
            let safe_lon = input
                .approx_lon
                .filter(|v| v.is_finite() && (-180.0..=180.0).contains(v));
            self.basins.insert(
                basin_id.to_string(),
                ActiveBasinRuntime {
                    basin_id: basin_id.to_string(),
                    display_name: input.display_name.clone(),
                    kind: input.kind,
                    expected_hz: safe_expected_hz,
                    approx_city: input.approx_city.clone(),
                    approx_country: input.approx_country.clone(),
                    approx_lat: safe_lat,
                    approx_lon: safe_lon,
                    event_timestamps_ms: VecDeque::with_capacity(64),
                    last_event_at_ms: now_ms,
                    pending_count: 0,
                    pending_chain_hash: [0u8; 32],
                    last_tick_leaf_hash_hex: hex::encode(input.leaf_digest),
                    current_fragment: input.fragment.clone(),
                    observed_hz: 0.0,
                },
            );
        }

        let basin = self
            .basins
            .get_mut(basin_id)
            .expect("basin inserted above");
        basin.display_name = input.display_name;
        basin.kind = input.kind;
        if input.expected_hz.is_finite() && input.expected_hz > 0.0 {
            basin.expected_hz = input.expected_hz;
        }
        if input.approx_city.is_some() {
            basin.approx_city = input.approx_city;
        }
        if input.approx_country.is_some() {
            basin.approx_country = input.approx_country;
        }
        if let Some(lat) = input
            .approx_lat
            .filter(|v| v.is_finite() && (-90.0..=90.0).contains(v))
        {
            basin.approx_lat = Some(lat);
        }
        if let Some(lon) = input
            .approx_lon
            .filter(|v| v.is_finite() && (-180.0..=180.0).contains(v))
        {
            basin.approx_lon = Some(lon);
        }

        basin.last_event_at_ms = basin.last_event_at_ms.max(now_ms);
        if basin.event_timestamps_ms.len() >= BASIN_TIMESTAMPS_MAX {
            basin.event_timestamps_ms.pop_front();
        }
        basin.event_timestamps_ms.push_back(now_ms);

        let mut h = blake3::Hasher::new();
        h.update(format!("{ARCHITECT_DOMAIN_PREFIX}:BASIN_TICK_AGG").as_bytes());
        h.update(&(basin.basin_id.len() as u32).to_be_bytes());
        h.update(basin.basin_id.as_bytes());
        h.update(&basin.pending_chain_hash);
        h.update(&input.leaf_digest);
        h.update(input.fragment.as_str().as_bytes());
        h.update(&now_ms.to_be_bytes());
        basin.pending_chain_hash = *h.finalize().as_bytes();
        basin.pending_count = basin.pending_count.saturating_add(1);
    }

    pub fn active_basins_len(&self) -> usize {
        self.basins.len()
    }

    pub fn advance_tick(&mut self, tick_unix_sec: i64, prev_pulse_hash: [u8; 32]) -> TickOutput {
        if self.started_tick.is_none() {
            self.started_tick = Some(tick_unix_sec);
        }
        self.last_tick = tick_unix_sec;
        self.prune_expired_dynamic_usgs(tick_unix_sec.saturating_mul(1000));

        let tick_tide: Vec<TideEvent> = std::mem::take(&mut self.pending_tide);
        let tick_bio: Vec<BioPulseTickEvent> = std::mem::take(&mut self.pending_bio);
        let tick_maritime: Vec<LighthouseDropEvent> = std::mem::take(&mut self.pending_maritime);
        let tick_kraken: Vec<KrakenAlert> = std::mem::take(&mut self.pending_kraken);

        let tick_now_ms = tick_unix_sec.saturating_mul(1000);
        self.prune_expired_basins(tick_now_ms);

        let window_start_ms = tick_now_ms.saturating_sub(BASIN_RATE_WINDOW_MS);
        let mut collapsed_basin_frags: Vec<TwoCharFragment> = Vec::new();
        for basin in self.basins.values_mut() {
            basin
                .event_timestamps_ms
                .retain(|&ts| ts >= window_start_ms);
            basin.observed_hz = if basin.event_timestamps_ms.is_empty() {
                0.0
            } else {
                let min_ts = basin
                    .event_timestamps_ms
                    .iter()
                    .copied()
                    .min()
                    .unwrap_or(tick_now_ms);
                let active_window_secs =
                    ((tick_now_ms.saturating_sub(min_ts).max(0)) as f64 / 1000.0).clamp(1.0, 60.0);
                basin.event_timestamps_ms.len() as f64 / active_window_secs
            };

            if basin.pending_count > 0 {
                let mut h = blake3::Hasher::new();
                h.update(format!("{ARCHITECT_DOMAIN_PREFIX}:BASIN_TICK_LEAF").as_bytes());
                h.update(&(basin.basin_id.len() as u32).to_be_bytes());
                h.update(basin.basin_id.as_bytes());
                h.update(&tick_unix_sec.to_be_bytes());
                h.update(&prev_pulse_hash);
                h.update(&basin.pending_chain_hash);
                h.update(&(basin.pending_count as u64).to_be_bytes());
                let leaf: [u8; 32] = *h.finalize().as_bytes();
                basin.last_tick_leaf_hash_hex = hex::encode(leaf);
                basin.current_fragment = extract_two_char_from_digest(&leaf);
                basin.pending_count = 0;
                basin.pending_chain_hash = [0u8; 32];
                collapsed_basin_frags.push(basin.current_fragment.clone());
            }
        }

        if !tick_tide.is_empty()
            || !tick_bio.is_empty()
            || !tick_maritime.is_empty()
            || !tick_kraken.is_empty()
            || !collapsed_basin_frags.is_empty()
        {
            self.last_any_input_tick = Some(
                self.last_any_input_tick
                    .map_or(tick_unix_sec, |prev| prev.max(tick_unix_sec)),
            );
        }

        for ev in &tick_tide {
            self.push_tide_ring(tick_unix_sec, ev.fragment.clone());
        }
        for frag in collapsed_basin_frags {
            self.push_tide_ring(tick_unix_sec, frag);
        }
        for ev in &tick_bio {
            if self.recent_bio.len() >= 512 {
                self.recent_bio.pop_front();
            }
            self.recent_bio.push_back((tick_unix_sec, ev.clone()));
            self.push_tide_ring(tick_unix_sec, ev.fragment.clone());
        }
        for ev in &tick_maritime {
            self.push_tide_ring(tick_unix_sec, ev.fragment.clone());
        }
        for alert in &tick_kraken {
            self.push_tide_ring(tick_unix_sec, alert.fragment.clone());
        }

        // Expire fragments older than 60s
        while let Some(front) = self.tide_ring.front() {
            if tick_unix_sec - front.tick_unix_sec > RING_WINDOW_SEC {
                self.tide_ring.pop_front();
            } else {
                break;
            }
        }
        while let Some((ts, _)) = self.recent_bio.front() {
            if tick_unix_sec - *ts > RING_WINDOW_SEC {
                self.recent_bio.pop_front();
            } else {
                break;
            }
        }

        // Advance existing waves and retire expired ones
        self.active_waves.retain_mut(|w| {
            let age = tick_unix_sec - w.born_tick_unix_sec;
            if age > WAVE_LIFETIME_SEC {
                false
            } else {
                w.radius_km = (age.max(0) as f64) * w.speed_km_per_sec;
                true
            }
        });

        // Spawn new expanding wave from an active buoy selected by prev_pulse_hash + tick
        if !self.buoys.is_empty() {
            let keys: Vec<String> = self.buoys.keys().cloned().collect();
            let selector = u64::from_be_bytes(prev_pulse_hash[..8].try_into().expect("8 bytes"))
                .wrapping_add(tick_unix_sec as u64) as usize;
            let origin_id = &keys[selector % keys.len()];
            let origin = &self.buoys[origin_id];
            let seed_frag = tick_tide
                .first()
                .map(|e| e.fragment.clone())
                .or_else(|| tick_bio.first().map(|e| e.fragment.clone()))
                .unwrap_or_else(|| origin.current_fragment.clone());

            self.active_waves.push(WaveFront {
                wave_id: format!("w-{tick_unix_sec}-{origin_id}"),
                origin_buoy_id: origin.buoy_id.clone(),
                origin_lat: origin.lat,
                origin_lon: origin.lon,
                born_tick_unix_sec: tick_unix_sec,
                radius_km: 0.0,
                speed_km_per_sec: WAVE_SPEED_KM_S,
                bandwidth_km: WAVE_BANDWIDTH_KM,
                seed_fragment: seed_frag,
            });
        }

        // Spawn expanding waves from every Lighthouse that received a vessel/customs drop this tick
        for drop_ev in tick_maritime.iter().take(4) {
            self.active_waves.push(WaveFront {
                wave_id: format!("lh-{tick_unix_sec}-{}", drop_ev.lighthouse_id),
                origin_buoy_id: drop_ev.lighthouse_id.clone(),
                origin_lat: drop_ev.lat,
                origin_lon: drop_ev.lon,
                born_tick_unix_sec: tick_unix_sec,
                radius_km: 0.0,
                speed_km_per_sec: WAVE_SPEED_KM_S,
                bandwidth_km: WAVE_BANDWIDTH_KM,
                seed_fragment: drop_ev.fragment.clone(),
            });
        }

        // Update each buoy's live 2-char fragment whenever an expanding wave sweeps across it
        let tide_frags: Vec<TwoCharFragment> =
            tick_tide.iter().map(|e| e.fragment.clone()).collect();
        let bio_frags: Vec<TwoCharFragment> = tick_bio.iter().map(|e| e.fragment.clone()).collect();
        let maritime_frags: Vec<TwoCharFragment> =
            tick_maritime.iter().map(|e| e.fragment.clone()).collect();
        let tide_batch_hash = compute_tide_batch_hash(&tide_frags, &bio_frags, &maritime_frags);

        for buoy in self.buoys.values_mut() {
            let mut h = Sha3_256::new();
            h.update(format!("{ARCHITECT_DOMAIN_PREFIX}:BUOY_TICK").as_bytes());
            h.update(buoy.root_hex.as_bytes());
            h.update(tick_unix_sec.to_be_bytes());
            h.update(prev_pulse_hash);
            h.update(tide_batch_hash);
            for w in &self.active_waves {
                let d = haversine_km(buoy.lat, buoy.lon, w.origin_lat, w.origin_lon);
                if (d - w.radius_km).abs() <= w.bandwidth_km {
                    h.update(w.wave_id.as_bytes());
                    h.update(w.seed_fragment.as_str().as_bytes());
                }
            }
            let digest: [u8; 32] = h.finalize().into();
            buoy.current_fragment = extract_two_char_from_digest(&digest);
        }

        // Evaluate EntropyHealth
        let now_ms = tick_unix_sec * 1000;
        let fresh_buoys = self
            .buoys
            .values()
            .filter(|b| b.last_observed_at_ms > 0 && (now_ms - b.last_observed_at_ms) <= BUOY_FRESH_MS)
            .count();
        let unique_pairs: HashSet<&str> = self
            .tide_ring
            .iter()
            .map(|f| f.fragment.as_str())
            .collect();
        let last_seen = self
            .last_any_input_tick
            .unwrap_or_else(|| self.started_tick.unwrap_or(tick_unix_sec));
        let silent_sec = tick_unix_sec - last_seen;

        let health = if !self.os_rng_ok
            || (fresh_buoys == 0 && self.tide_ring.is_empty() && silent_sec > HALT_TIMEOUT_SEC)
        {
            EntropyHealth::Halted
        } else if fresh_buoys >= 3 && self.tide_ring.len() >= 64 && unique_pairs.len() >= 16 {
            EntropyHealth::Healthy
        } else {
            EntropyHealth::Degraded
        };
        self.last_health = health;

        let basin_states: Vec<BasinTickState> = self
            .basins
            .values()
            .map(|b| BasinTickState {
                basin_id: b.basin_id.clone(),
                display_name: b.display_name.clone(),
                kind: b.kind,
                approx_city: b.approx_city.clone(),
                approx_country: b.approx_country.clone(),
                approx_lat: b.approx_lat,
                approx_lon: b.approx_lon,
                observed_hz: b.observed_hz,
                expected_hz: b.expected_hz,
                current_fragment: b.current_fragment.clone(),
                leaf_hash_hex: b.last_tick_leaf_hash_hex.clone(),
                last_event_at_ms: b.last_event_at_ms,
            })
            .collect();

        TickOutput {
            tick_unix_sec,
            buoys: self.buoys.values().cloned().collect(),
            basins: basin_states,
            active_waves: self.active_waves.clone(),
            bio_events: tick_bio,
            maritime_events: tick_maritime,
            kraken_alerts: tick_kraken,
            tide_batch_hash,
            tide_count: tide_frags.len() as u32,
            bio_count: bio_frags.len() as u32,
            maritime_count: maritime_frags.len() as u32,
            health_status: health,
        }
    }

    fn push_tide_ring(&mut self, tick_unix_sec: i64, fragment: TwoCharFragment) {
        if self.tide_ring.len() >= RING_MAX_ITEMS {
            self.tide_ring.pop_front();
        }
        self.tide_ring.push_back(TimedFragment {
            tick_unix_sec,
            fragment,
        });
    }

    pub fn sample_field(&self, point: SpatialPointZoom) -> (u64, [u8; 64]) {
        let quadkey = encode_quadkey(point.lat, point.lon, point.zoom);
        let mut hasher = blake3::Hasher::new();
        hasher.update(format!("{ARCHITECT_DOMAIN_PREFIX}:WAVE_FIELD").as_bytes());
        hasher.update(&self.last_tick.to_be_bytes());
        hasher.update(&quadkey.to_be_bytes());
        hasher.update(&point.lat.to_bits().to_be_bytes());
        hasher.update(&point.lon.to_bits().to_be_bytes());
        hasher.update(&point.zoom.to_bits().to_be_bytes());

        // Sort buoys by geodesic distance to point and mix nearest 8
        let mut by_dist: Vec<(f64, &BuoyTickState)> = self
            .buoys
            .values()
            .map(|b| (haversine_km(point.lat, point.lon, b.lat, b.lon), b))
            .collect();
        by_dist.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (dist, b) in by_dist.into_iter().take(8) {
            hasher.update(b.buoy_id.as_bytes());
            hasher.update(b.current_fragment.as_str().as_bytes());
            hasher.update(&dist.to_bits().to_be_bytes());
        }

        // Mix active expanding wave fronts intersecting point
        for w in &self.active_waves {
            let d = haversine_km(point.lat, point.lon, w.origin_lat, w.origin_lon);
            let phase = d - w.radius_km;
            if phase.abs() <= w.bandwidth_km * 2.0 {
                hasher.update(w.wave_id.as_bytes());
                hasher.update(w.seed_fragment.as_str().as_bytes());
                hasher.update(&phase.to_bits().to_be_bytes());
            }
        }

        // Mix rolling 60s digital tide & FaceCheck bio-heartbeats
        for tf in &self.tide_ring {
            hasher.update(tf.fragment.as_str().as_bytes());
        }
        for (_, bio) in &self.recent_bio {
            hasher.update(bio.fish_id.as_bytes());
            hasher.update(bio.fragment.as_str().as_bytes());
        }
        for basin in self.basins.values() {
            hasher.update(basin.basin_id.as_bytes());
            hasher.update(basin.current_fragment.as_str().as_bytes());
        }

        let mut out = [0u8; 64];
        hasher.finalize_xof().fill(&mut out);
        (quadkey, out)
    }

    pub fn current_health(&self) -> EntropyHealth {
        self.last_health
    }

    pub fn buoy_states(&self) -> Vec<BuoyTickState> {
        self.buoys.values().cloned().collect()
    }

    pub fn buoy_fragment(&self, buoy_id: &str) -> Option<TwoCharFragment> {
        self.buoys.get(buoy_id).map(|b| b.current_fragment.clone())
    }
}
