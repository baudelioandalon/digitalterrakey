use digitalterrakey_domain::{
    resolve_fish_winner, ActiveFishDelta, BioPulseTickEvent, BuoyTickState, CoarseRegion,
    FaceCheckEventKind, FishPulseState, IdentityTier, PublicPulse, StreamDeltaEnvelope,
    StreamDeltaPayload, TravelingFragmentDelta, TwoCharFragment, WorldGenesis,
    DTK_STREAM_SCHEMA_VERSION,
};
use digitalterrakey_wave::haversine_km;
use std::cmp::Reverse;
use std::collections::{HashMap, VecDeque};

pub const MAX_RING_PULSES: usize = 60;
pub const MAX_ACTIVE_FISH_RAM: usize = 2048;
pub const FISH_FADING_AFTER_SECS: i64 = 100;
pub const FISH_FLATLINE_AFTER_SECS: i64 = 300;
const MAX_TRAVELING_FRAGMENTS_PER_TICK: usize = 64;
const MAX_BIO_FRAGMENTS_PER_TICK: usize = 32;
const MAX_ACTIVE_SCHOOL_DELTA: usize = 256;

const DEFAULT_SCHOOLS: &[(&str, f64, f64)] = &[
    ("school-north-pacific", 35.0, -155.0),
    ("school-north-atlantic", 38.0, -42.0),
    ("school-caribbean-gulf", 22.5, -84.0),
    ("school-south-pacific", -24.0, -125.0),
    ("school-indian-ocean", -10.0, 75.0),
    ("school-baltic-nordic", 58.5, 19.5),
];

#[derive(Debug, Clone)]
struct ActiveFishEntry {
    fish_id_short: String,
    species_id: &'static str,
    school_id: &'static str,
    is_master: bool,
    identity_tier: IdentityTier,
    pulse_state: FishPulseState,
    lat: f64,
    lon: f64,
    last_fragment: TwoCharFragment,
    born_at_ms: i64,
    last_heartbeat_sec: i64,
}

fn short_fish_id(fish_id: &str) -> String {
    fish_id.chars().take(16).collect()
}

fn species_for_bio(is_master: bool, tier: IdentityTier) -> &'static str {
    if is_master {
        "facecheck_master"
    } else {
        match tier {
            IdentityTier::KycIdVerified => "facecheck_kyc_verified",
            IdentityTier::BiometricOnly => "facecheck_standard",
            IdentityTier::Unverified => "anonymous_digital",
        }
    }
}

fn resolve_fish_location(
    fish_id: &str,
    coarse_region: Option<CoarseRegion>,
) -> (&'static str, f64, f64) {
    if let Some(region) = coarse_region {
        let nearest = DEFAULT_SCHOOLS
            .iter()
            .min_by(|a, b| {
                let da = haversine_km(region.lat, region.lon, a.1, a.2);
                let db = haversine_km(region.lat, region.lon, b.1, b.2);
                da.total_cmp(&db)
            })
            .expect("DEFAULT_SCHOOLS is non-empty");
        return (nearest.0, region.lat, region.lon);
    }
    let b0 = fish_id.as_bytes().first().copied().unwrap_or(0) as usize;
    DEFAULT_SCHOOLS[b0 % DEFAULT_SCHOOLS.len()]
}

/// Bounded in-memory ring buffer and active school state for zero-DB 1 Hz streaming.
pub struct InMemoryRingSink {
    genesis: WorldGenesis,
    pulses: VecDeque<(PublicPulse, Vec<BuoyTickState>)>,
    fish_map: HashMap<String, ActiveFishEntry>,
    next_seq: u64,
    latest_envelope: Option<StreamDeltaEnvelope>,
}

impl InMemoryRingSink {
    pub fn new(genesis: WorldGenesis) -> Self {
        Self {
            genesis,
            pulses: VecDeque::with_capacity(MAX_RING_PULSES),
            fish_map: HashMap::new(),
            next_seq: 0,
            latest_envelope: None,
        }
    }

    pub fn genesis(&self) -> &WorldGenesis {
        &self.genesis
    }

    pub fn existence_seq(&self) -> u64 {
        self.latest_envelope
            .as_ref()
            .map_or(0, |env| env.existence_seq)
    }

    pub fn retained_pulse_count(&self) -> usize {
        self.pulses.len()
    }

    pub fn active_fish_len(&self) -> usize {
        self.fish_map.len()
    }

    pub fn latest_pulse(&self) -> Option<PublicPulse> {
        self.pulses.back().map(|(p, _)| p.clone())
    }

    pub fn pulse_by_tick(&self, tick: i64) -> Option<PublicPulse> {
        self.pulses
            .iter()
            .rev()
            .find(|(p, _)| p.tick_unix_sec == tick)
            .map(|(p, _)| p.clone())
    }

    pub fn buoys_for_tick(&self, tick: i64) -> Option<Vec<BuoyTickState>> {
        self.pulses
            .iter()
            .rev()
            .find(|(p, _)| p.tick_unix_sec == tick)
            .map(|(_, buoys)| buoys.clone())
    }

    pub fn latest_envelope(&self) -> Option<StreamDeltaEnvelope> {
        self.latest_envelope.clone()
    }

    pub fn snapshot_delta(&self) -> Option<StreamDeltaEnvelope> {
        self.latest_envelope()
    }

    fn evict_stalest_fish_if_full(&mut self, incoming_fish_id: &str) {
        if self.fish_map.contains_key(incoming_fish_id) || self.fish_map.len() < MAX_ACTIVE_FISH_RAM
        {
            return;
        }
        if let Some(evict_id) = self
            .fish_map
            .iter()
            .min_by(|(id_a, a), (id_b, b)| {
                a.last_heartbeat_sec
                    .cmp(&b.last_heartbeat_sec)
                    .then_with(|| id_a.cmp(id_b))
            })
            .map(|(id, _)| id.clone())
        {
            self.fish_map.remove(&evict_id);
        }
    }

    fn upsert_fish_from_bio(
        &mut self,
        bio: &BioPulseTickEvent,
        occurred_sec: i64,
    ) -> (String, f64, f64) {
        self.evict_stalest_fish_if_full(&bio.fish_id);
        let occurred_ms = if bio.occurred_at_ms > 0 {
            bio.occurred_at_ms
        } else {
            occurred_sec.saturating_mul(1000)
        };

        if let Some(existing) = self.fish_map.get_mut(&bio.fish_id) {
            existing.is_master |= bio.is_master;
            existing.identity_tier = bio.identity_tier;
            existing.species_id = species_for_bio(existing.is_master, existing.identity_tier);
            existing.born_at_ms = existing.born_at_ms.min(occurred_ms);
            existing.last_heartbeat_sec = existing.last_heartbeat_sec.max(occurred_sec);
            existing.last_fragment = bio.fragment.clone();
            if let Some(region) = bio.coarse_region {
                let (school_id, lat, lon) = resolve_fish_location(&bio.fish_id, Some(region));
                existing.school_id = school_id;
                existing.lat = lat;
                existing.lon = lon;
            }
            return (existing.fish_id_short.clone(), existing.lat, existing.lon);
        }

        let (school_id, lat, lon) = resolve_fish_location(&bio.fish_id, bio.coarse_region);
        let fish_id_short = short_fish_id(&bio.fish_id);
        let entry = ActiveFishEntry {
            fish_id_short: fish_id_short.clone(),
            species_id: species_for_bio(bio.is_master, bio.identity_tier),
            school_id,
            is_master: bio.is_master,
            identity_tier: bio.identity_tier,
            pulse_state: FishPulseState::Active,
            lat,
            lon,
            last_fragment: bio.fragment.clone(),
            born_at_ms: occurred_ms,
            last_heartbeat_sec: occurred_sec,
        };
        self.fish_map.insert(bio.fish_id.clone(), entry);
        (fish_id_short, lat, lon)
    }

    fn apply_bio_event(&mut self, bio: &BioPulseTickEvent, tick_sec: i64) -> (String, f64, f64) {
        let occurred_sec = if bio.occurred_at_ms > 0 {
            bio.occurred_at_ms / 1000
        } else {
            tick_sec
        };

        if bio.event_kind == FaceCheckEventKind::Consume {
            if let Some(ref peer_id) = bio.consumed_fish_id {
                if peer_id != &bio.fish_id {
                    let occurred_ms = if bio.occurred_at_ms > 0 {
                        bio.occurred_at_ms
                    } else {
                        occurred_sec.saturating_mul(1000)
                    };
                    let (actor_master, actor_born) = self
                        .fish_map
                        .get(&bio.fish_id)
                        .map_or((bio.is_master, occurred_ms), |e| {
                            (e.is_master || bio.is_master, e.born_at_ms.min(occurred_ms))
                        });
                    let (peer_master, peer_born) = self.fish_map.get(peer_id).map_or(
                        (
                            bio.peer_is_master.unwrap_or(false),
                            bio.peer_born_at_ms.unwrap_or(occurred_ms),
                        ),
                        |e| {
                            (
                                e.is_master || bio.peer_is_master.unwrap_or(false),
                                e.born_at_ms,
                            )
                        },
                    );

                    let (winner_id, loser_id, _) = resolve_fish_winner(
                        (&bio.fish_id, actor_master, actor_born),
                        (peer_id.as_str(), peer_master, peer_born),
                    );
                    let winner_owned = winner_id.to_string();
                    let loser_owned = loser_id.to_string();
                    let actor_won = winner_owned == bio.fish_id;
                    let winner_is_master = if actor_won { actor_master } else { peer_master };
                    let winner_born_at_ms = if actor_won { actor_born } else { peer_born };

                    self.fish_map.remove(&loser_owned);
                    if let Some(winner_entry) = self.fish_map.get_mut(&winner_owned) {
                        winner_entry.is_master |= winner_is_master;
                        if actor_won {
                            winner_entry.identity_tier = bio.identity_tier;
                            winner_entry.born_at_ms = winner_entry.born_at_ms.min(occurred_ms);
                            if let Some(region) = bio.coarse_region {
                                let (school_id, lat, lon) =
                                    resolve_fish_location(&winner_owned, Some(region));
                                winner_entry.school_id = school_id;
                                winner_entry.lat = lat;
                                winner_entry.lon = lon;
                            }
                        }
                        winner_entry.species_id =
                            species_for_bio(winner_entry.is_master, winner_entry.identity_tier);
                        winner_entry.last_heartbeat_sec =
                            winner_entry.last_heartbeat_sec.max(occurred_sec);
                        winner_entry.last_fragment = bio.fragment.clone();
                        return (
                            winner_entry.fish_id_short.clone(),
                            winner_entry.lat,
                            winner_entry.lon,
                        );
                    }

                    // Winner was not in RAM yet -> materialize after loser removal without premature eviction
                    self.evict_stalest_fish_if_full(&winner_owned);
                    let (identity_tier, coarse_region) = if actor_won {
                        (bio.identity_tier, bio.coarse_region)
                    } else {
                        (IdentityTier::Unverified, None)
                    };
                    let (school_id, lat, lon) = resolve_fish_location(&winner_owned, coarse_region);
                    let fish_id_short = short_fish_id(&winner_owned);
                    let entry = ActiveFishEntry {
                        fish_id_short: fish_id_short.clone(),
                        species_id: species_for_bio(winner_is_master, identity_tier),
                        school_id,
                        is_master: winner_is_master,
                        identity_tier,
                        pulse_state: FishPulseState::Active,
                        lat,
                        lon,
                        last_fragment: bio.fragment.clone(),
                        born_at_ms: winner_born_at_ms,
                        last_heartbeat_sec: occurred_sec,
                    };
                    self.fish_map.insert(winner_owned, entry);
                    return (fish_id_short, lat, lon);
                }
            }
        }

        self.upsert_fish_from_bio(bio, occurred_sec)
    }

    pub fn record_tick(
        &mut self,
        pulse: PublicPulse,
        buoys: Vec<BuoyTickState>,
        bio_events: Vec<BioPulseTickEvent>,
    ) -> StreamDeltaEnvelope {
        let tick_sec = pulse.tick_unix_sec;
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        let elapsed_since_genesis_sec = self.genesis.elapsed_since_genesis(tick_sec);

        let mut traveling_fragments = Vec::new();
        for bio in &bio_events {
            let (short_id, lat, lon) = self.apply_bio_event(bio, tick_sec);
            if traveling_fragments.len() < MAX_BIO_FRAGMENTS_PER_TICK {
                traveling_fragments.push(TravelingFragmentDelta {
                    source_kind: "bio_pulse".to_string(),
                    source_id: short_id,
                    lat,
                    lon,
                    fragment: bio.fragment.clone(),
                    observed_hz: Some(1.0),
                });
            }
        }

        for entry in self.fish_map.values_mut() {
            let idle_secs = tick_sec.saturating_sub(entry.last_heartbeat_sec).max(0);
            entry.pulse_state = FishPulseState::from_idle_secs(
                idle_secs,
                FISH_FADING_AFTER_SECS,
                FISH_FLATLINE_AFTER_SECS,
            );
        }

        let active_fish_count = self
            .fish_map
            .values()
            .filter(|f| f.pulse_state != FishPulseState::Flatline)
            .count();

        let mut active_school_delta: Vec<ActiveFishDelta> = self
            .fish_map
            .values()
            .map(|f| ActiveFishDelta {
                fish_id_short: f.fish_id_short.clone(),
                species_id: f.species_id.to_string(),
                school_id: f.school_id.to_string(),
                is_master: f.is_master,
                kyc_id_verified: f.identity_tier == IdentityTier::KycIdVerified,
                pulse_state: f.pulse_state,
                lat: f.lat,
                lon: f.lon,
                last_fragment: f.last_fragment.clone(),
                last_heartbeat_sec: f.last_heartbeat_sec,
                birth_existence_seq: 0,
                ecg_amplitude: 1.0,
            })
            .collect();
        active_school_delta.sort_by(|a, b| {
            Reverse(a.last_heartbeat_sec)
                .cmp(&Reverse(b.last_heartbeat_sec))
                .then_with(|| a.fish_id_short.cmp(&b.fish_id_short))
        });
        active_school_delta.truncate(MAX_ACTIVE_SCHOOL_DELTA);

        let remaining_frag_slots =
            MAX_TRAVELING_FRAGMENTS_PER_TICK.saturating_sub(traveling_fragments.len());
        if remaining_frag_slots > 0 && !buoys.is_empty() {
            let mut buoy_refs: Vec<&BuoyTickState> = buoys.iter().collect();
            buoy_refs.sort_by(|a, b| {
                Reverse(a.last_observed_at_ms)
                    .cmp(&Reverse(b.last_observed_at_ms))
                    .then_with(|| a.buoy_id.cmp(&b.buoy_id))
            });
            let total = buoy_refs.len();
            let take_count = remaining_frag_slots.min(total);
            let offset = if total > take_count {
                ((seq as usize).saturating_mul(take_count)) % total
            } else {
                0
            };
            for i in 0..take_count {
                let b = buoy_refs[(offset + i) % total];
                traveling_fragments.push(TravelingFragmentDelta {
                    source_kind: "buoy".to_string(),
                    source_id: b.buoy_id.clone(),
                    lat: b.lat,
                    lon: b.lon,
                    fragment: b.current_fragment.clone(),
                    observed_hz: None,
                });
            }
        }

        let active_buoys_count = buoys.len();
        if self.pulses.len() >= MAX_RING_PULSES {
            self.pulses.pop_front();
        }
        self.pulses.push_back((pulse.clone(), buoys));

        let envelope = StreamDeltaEnvelope {
            stream_schema: DTK_STREAM_SCHEMA_VERSION.to_string(),
            world_id: self.genesis.world_id.clone(),
            genesis_unix_sec: self.genesis.genesis_unix_sec,
            existence_seq: seq,
            elapsed_since_genesis_sec,
            health_status: pulse.health_status,
            pulse,
            delta: StreamDeltaPayload {
                active_buoys_count,
                active_basins_count: 1,
                active_fish_count,
                traveling_fragments,
                active_school_delta,
                basins_merkle_root: String::new(),
                active_basins: Vec::new(),
            },
        };
        self.latest_envelope = Some(envelope.clone());
        envelope
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use digitalterrakey_crypto::BeaconSigner;
    use digitalterrakey_domain::{
        BioPulseTickEvent, BuoyOrigin, BuoySourceKind, BuoyTickState, CoarseRegion, EntropyHealth,
        FaceCheckEventKind, FishPulseState, IdentityTier, TwoCharFragment, WorldGenesis,
        ARCHITECT_VERSION, DTK_CATALOG_VERSION, DTK_STREAM_SCHEMA_VERSION,
    };

    fn test_genesis(genesis_unix_sec: i64) -> WorldGenesis {
        WorldGenesis {
            world_id: "DTK-W01".into(),
            architect_version: ARCHITECT_VERSION.into(),
            catalog_version: DTK_CATALOG_VERSION.into(),
            spec_sha256: "a".repeat(64),
            genesis_unix_sec,
            beacon_pubkey_hex: "b".repeat(64),
        }
    }

    fn sample_buoy(id: &str, frag: TwoCharFragment, observed_ms: i64) -> BuoyTickState {
        let origin = BuoyOrigin {
            buoy_id: id.into(),
            name: format!("Buoy {id}"),
            source_kind: BuoySourceKind::NoaaNdbc,
            lat: 20.66,
            lon: -103.35,
        };
        BuoyTickState {
            buoy_id: origin.buoy_id,
            name: origin.name,
            source_kind: origin.source_kind,
            lat: origin.lat,
            lon: origin.lon,
            root_hex: "c".repeat(64),
            current_fragment: frag,
            last_observed_at_ms: observed_ms,
        }
    }

    #[test]
    fn ring_sink_bounds_to_sixty_ticks_tracks_existence_seq_and_fish_lifecycle() {
        let mut ring = InMemoryRingSink::new(test_genesis(1_000));
        let signer = BeaconSigner::from_seed([5u8; 32]);

        assert_eq!(ring.existence_seq(), 0);
        assert_eq!(ring.retained_pulse_count(), 0);
        assert!(ring.latest_pulse().is_none());
        assert!(ring.latest_envelope().is_none());
        assert!(ring.snapshot_delta().is_none());

        for i in 0..75_i64 {
            let p = signer.sign_pulse(
                1_000 + i,
                [0u8; 32],
                [1u8; 32],
                [2u8; 32],
                EntropyHealth::Healthy,
                0,
                0,
                0,
            );
            let env = ring.record_tick(p, vec![], vec![]);
            assert_eq!(env.stream_schema, DTK_STREAM_SCHEMA_VERSION);
            assert_eq!(env.existence_seq, i as u64);
            assert_eq!(env.elapsed_since_genesis_sec, i as u64);
        }

        assert_eq!(MAX_RING_PULSES, 60);
        assert_eq!(ring.retained_pulse_count(), 60);
        assert_eq!(ring.existence_seq(), 74);
        assert_eq!(ring.latest_pulse().unwrap().tick_unix_sec, 1_074);
        assert!(ring.pulse_by_tick(1_000).is_none());
        assert!(ring.pulse_by_tick(1_014).is_none());
        assert!(ring.pulse_by_tick(1_015).is_some());
        assert!(ring.pulse_by_tick(1_074).is_some());
        assert_eq!(ring.latest_envelope().unwrap().existence_seq, 74);
    }

    #[test]
    fn ring_sink_tracks_fish_active_fading_flatline_consumption_and_cap() {
        let mut ring = InMemoryRingSink::new(test_genesis(1_000));
        let signer = BeaconSigner::from_seed([9u8; 32]);
        let buoy = sample_buoy(
            "NDBC-46026",
            TwoCharFragment::new('3', 'b').unwrap(),
            1_000_000,
        );

        let fish_a = "a".repeat(64);
        let bio_birth = BioPulseTickEvent {
            fish_id: fish_a.clone(),
            event_kind: FaceCheckEventKind::Birth,
            identity_tier: IdentityTier::KycIdVerified,
            is_master: false,
            consumed_fish_id: None,
            peer_is_master: None,
            peer_born_at_ms: None,
            fragment: TwoCharFragment::new('4', 'd').unwrap(),
            coarse_region: Some(CoarseRegion {
                lat: 20.66,
                lon: -103.35,
                precision_km: 15.0,
            }),
            occurred_at_ms: 1_000_000,
        };

        let p0 = signer.sign_pulse(
            1_000,
            [0u8; 32],
            [1u8; 32],
            [2u8; 32],
            EntropyHealth::Healthy,
            1,
            1,
            0,
        );
        let env0 = ring.record_tick(p0, vec![buoy.clone()], vec![bio_birth]);
        assert_eq!(env0.delta.active_buoys_count, 1);
        assert_eq!(env0.delta.active_fish_count, 1);
        assert_eq!(env0.delta.active_school_delta.len(), 1);
        assert_eq!(
            env0.delta.active_school_delta[0].pulse_state,
            FishPulseState::Active
        );
        assert_eq!(
            env0.delta.active_school_delta[0].species_id,
            "facecheck_kyc_verified"
        );
        assert!(env0.delta.active_school_delta[0].kyc_id_verified);
        assert!(env0
            .delta
            .traveling_fragments
            .iter()
            .any(|f| f.source_kind == "bio_pulse" && f.fragment.as_str() == "4d"));
        assert!(env0
            .delta
            .traveling_fragments
            .iter()
            .any(|f| f.source_id == "NDBC-46026" && f.fragment.as_str() == "3b"));
        assert_eq!(ring.buoys_for_tick(1_000).unwrap().len(), 1);

        // Advance +100s without heartbeat -> Fading
        let p_fade = signer.sign_pulse(
            1_100,
            [0u8; 32],
            [1u8; 32],
            [2u8; 32],
            EntropyHealth::Healthy,
            0,
            0,
            0,
        );
        let env_fade = ring.record_tick(p_fade, vec![buoy.clone()], vec![]);
        assert_eq!(env_fade.delta.active_fish_count, 1);
        assert_eq!(
            env_fade.delta.active_school_delta[0].pulse_state,
            FishPulseState::Fading
        );

        // Advance +300s without heartbeat -> Flatline
        let p_flat = signer.sign_pulse(
            1_300,
            [0u8; 32],
            [1u8; 32],
            [2u8; 32],
            EntropyHealth::Healthy,
            0,
            0,
            0,
        );
        let env_flat = ring.record_tick(p_flat, vec![buoy.clone()], vec![]);
        assert_eq!(env_flat.delta.active_fish_count, 0);
        assert_eq!(
            env_flat.delta.active_school_delta[0].pulse_state,
            FishPulseState::Flatline
        );

        // Master fish consumes fish_a -> MasterPrecedence retains master and removes loser
        let fish_master = "b".repeat(64);
        let consume = BioPulseTickEvent {
            fish_id: fish_master.clone(),
            event_kind: FaceCheckEventKind::Consume,
            identity_tier: IdentityTier::KycIdVerified,
            is_master: true,
            consumed_fish_id: Some(fish_a),
            peer_is_master: Some(false),
            peer_born_at_ms: Some(1_000_000),
            fragment: TwoCharFragment::new('9', 'f').unwrap(),
            coarse_region: None,
            occurred_at_ms: 1_301_000,
        };
        let p_consume = signer.sign_pulse(
            1_301,
            [0u8; 32],
            [1u8; 32],
            [2u8; 32],
            EntropyHealth::Healthy,
            0,
            1,
            0,
        );
        let env_consume = ring.record_tick(p_consume, vec![buoy], vec![consume]);
        assert_eq!(env_consume.delta.active_fish_count, 1);
        assert_eq!(env_consume.delta.active_school_delta.len(), 1);
        assert_eq!(
            env_consume.delta.active_school_delta[0].species_id,
            "facecheck_master"
        );
        assert!(env_consume.delta.active_school_delta[0].is_master);

        // Bound active fish RAM map to MAX_ACTIVE_FISH_RAM (2048)
        let mut batch = Vec::with_capacity(MAX_ACTIVE_FISH_RAM + 64);
        for idx in 0..(MAX_ACTIVE_FISH_RAM + 64) {
            let fid = format!("{idx:064x}");
            batch.push(BioPulseTickEvent {
                fish_id: fid,
                event_kind: FaceCheckEventKind::Birth,
                identity_tier: IdentityTier::BiometricOnly,
                is_master: false,
                consumed_fish_id: None,
                peer_is_master: None,
                peer_born_at_ms: None,
                fragment: TwoCharFragment::new('1', 'a').unwrap(),
                coarse_region: None,
                occurred_at_ms: 1_302_000 + (idx as i64),
            });
        }
        let p_cap = signer.sign_pulse(
            1_305,
            [0u8; 32],
            [1u8; 32],
            [2u8; 32],
            EntropyHealth::Healthy,
            0,
            batch.len() as u32,
            0,
        );
        let env_cap = ring.record_tick(p_cap, vec![], batch);
        assert_eq!(MAX_ACTIVE_FISH_RAM, 2048);
        assert_eq!(env_cap.delta.active_fish_count, MAX_ACTIVE_FISH_RAM);
        assert!(ring.active_fish_len() <= MAX_ACTIVE_FISH_RAM);
    }

    #[test]
    fn consume_promotes_existing_ram_peer_to_master_and_avoids_premature_eviction_at_capacity() {
        let mut ring = InMemoryRingSink::new(test_genesis(1_000));
        let signer = BeaconSigner::from_seed([12u8; 32]);
        let frag = TwoCharFragment::new('5', 'e').unwrap();

        // Part (a): existing non-master KYC peer in RAM wins via peer_is_master = Some(true)
        let peer_id = "1".repeat(64);
        let actor_id = "2".repeat(64);
        let challenger_id = "3".repeat(64);

        let p0 = signer.sign_pulse(
            1_000,
            [0u8; 32],
            [1u8; 32],
            [2u8; 32],
            EntropyHealth::Healthy,
            0,
            1,
            0,
        );
        let env0 = ring.record_tick(
            p0,
            vec![],
            vec![BioPulseTickEvent {
                fish_id: peer_id.clone(),
                event_kind: FaceCheckEventKind::Birth,
                identity_tier: IdentityTier::KycIdVerified,
                is_master: false,
                consumed_fish_id: None,
                peer_is_master: None,
                peer_born_at_ms: None,
                fragment: frag.clone(),
                coarse_region: None,
                occurred_at_ms: 1_000_000,
            }],
        );
        assert!(!env0.delta.active_school_delta[0].is_master);
        assert_eq!(
            env0.delta.active_school_delta[0].species_id,
            "facecheck_kyc_verified"
        );

        let p1 = signer.sign_pulse(
            1_001,
            [0u8; 32],
            [1u8; 32],
            [2u8; 32],
            EntropyHealth::Healthy,
            0,
            1,
            0,
        );
        let env1 = ring.record_tick(
            p1,
            vec![],
            vec![BioPulseTickEvent {
                fish_id: actor_id,
                event_kind: FaceCheckEventKind::Consume,
                identity_tier: IdentityTier::BiometricOnly,
                is_master: false,
                consumed_fish_id: Some(peer_id.clone()),
                peer_is_master: Some(true),
                peer_born_at_ms: Some(1_000_000),
                fragment: frag.clone(),
                coarse_region: None,
                occurred_at_ms: 1_001_000,
            }],
        );
        assert_eq!(env1.delta.active_school_delta.len(), 1);
        assert_eq!(
            env1.delta.active_school_delta[0].fish_id_short,
            short_fish_id(&peer_id)
        );
        assert!(
            env1.delta.active_school_delta[0].is_master,
            "existing RAM peer promoted via peer_is_master=Some(true) must become master"
        );
        assert_eq!(
            env1.delta.active_school_delta[0].species_id,
            "facecheck_master"
        );
        assert!(env1.delta.active_school_delta[0].kyc_id_verified);

        // Subsequent Consume where an older non-master fish interacts with peer_id without peer_is_master:
        // peer_id MUST still win via MasterPrecedence because RAM is_master was promoted.
        let p2 = signer.sign_pulse(
            1_002,
            [0u8; 32],
            [1u8; 32],
            [2u8; 32],
            EntropyHealth::Healthy,
            0,
            2,
            0,
        );
        let env2 = ring.record_tick(
            p2,
            vec![],
            vec![
                BioPulseTickEvent {
                    fish_id: challenger_id.clone(),
                    event_kind: FaceCheckEventKind::Birth,
                    identity_tier: IdentityTier::BiometricOnly,
                    is_master: false,
                    consumed_fish_id: None,
                    peer_is_master: None,
                    peer_born_at_ms: None,
                    fragment: frag.clone(),
                    coarse_region: None,
                    occurred_at_ms: 500_000,
                },
                BioPulseTickEvent {
                    fish_id: challenger_id,
                    event_kind: FaceCheckEventKind::Consume,
                    identity_tier: IdentityTier::BiometricOnly,
                    is_master: false,
                    consumed_fish_id: Some(peer_id.clone()),
                    peer_is_master: None,
                    peer_born_at_ms: None,
                    fragment: frag.clone(),
                    coarse_region: None,
                    occurred_at_ms: 1_002_000,
                },
            ],
        );
        assert_eq!(env2.delta.active_school_delta.len(), 1);
        assert_eq!(
            env2.delta.active_school_delta[0].fish_id_short,
            short_fish_id(&peer_id)
        );
        assert!(env2.delta.active_school_delta[0].is_master);

        // Part (b): Consume at MAX_ACTIVE_FISH_RAM capacity must NOT evict an unrelated third fish
        // when either bio.fish_id or peer_id is removed as loser.
        let mut full_ring = InMemoryRingSink::new(test_genesis(2_000));
        let mut births = Vec::with_capacity(MAX_ACTIVE_FISH_RAM);
        for idx in 0..MAX_ACTIVE_FISH_RAM {
            births.push(BioPulseTickEvent {
                fish_id: format!("{idx:064x}"),
                event_kind: FaceCheckEventKind::Birth,
                identity_tier: IdentityTier::BiometricOnly,
                is_master: false,
                consumed_fish_id: None,
                peer_is_master: None,
                peer_born_at_ms: None,
                fragment: frag.clone(),
                coarse_region: None,
                occurred_at_ms: 2_000_000 + (idx as i64) * 1_000,
            });
        }
        let pf0 = signer.sign_pulse(
            4_048,
            [0u8; 32],
            [1u8; 32],
            [2u8; 32],
            EntropyHealth::Healthy,
            0,
            births.len() as u32,
            0,
        );
        let _ = full_ring.record_tick(pf0, vec![], births);
        assert_eq!(full_ring.active_fish_len(), MAX_ACTIVE_FISH_RAM);
        let stalest_third = format!("{:064x}", 0usize);
        let victim_peer = format!("{:064x}", MAX_ACTIVE_FISH_RAM - 1);
        let victim_actor = format!("{:064x}", MAX_ACTIVE_FISH_RAM - 2);
        assert!(full_ring.fish_map.contains_key(&stalest_third));

        // Case 1: New master actor consumes existing victim_peer -> victim_peer removed, stalest_third survives!
        let new_master_actor = "d".repeat(64);
        let pf1 = signer.sign_pulse(
            4_049,
            [0u8; 32],
            [1u8; 32],
            [2u8; 32],
            EntropyHealth::Healthy,
            0,
            1,
            0,
        );
        let _ = full_ring.record_tick(
            pf1,
            vec![],
            vec![BioPulseTickEvent {
                fish_id: new_master_actor.clone(),
                event_kind: FaceCheckEventKind::Consume,
                identity_tier: IdentityTier::KycIdVerified,
                is_master: true,
                consumed_fish_id: Some(victim_peer.clone()),
                peer_is_master: Some(false),
                peer_born_at_ms: None,
                fragment: frag.clone(),
                coarse_region: None,
                occurred_at_ms: 4_049_000,
            }],
        );
        assert_eq!(full_ring.active_fish_len(), MAX_ACTIVE_FISH_RAM);
        assert!(!full_ring.fish_map.contains_key(&victim_peer));
        assert!(full_ring.fish_map.contains_key(&new_master_actor));
        assert!(
            full_ring.fish_map.contains_key(&stalest_third),
            "unrelated stalest fish must not be evicted when peer_id is absorbed"
        );

        // Case 2: Existing victim_actor consumes/loses to new master peer -> victim_actor removed, stalest_third survives!
        let new_master_peer = "e".repeat(64);
        let pf2 = signer.sign_pulse(
            4_050,
            [0u8; 32],
            [1u8; 32],
            [2u8; 32],
            EntropyHealth::Healthy,
            0,
            1,
            0,
        );
        let _ = full_ring.record_tick(
            pf2,
            vec![],
            vec![BioPulseTickEvent {
                fish_id: victim_actor.clone(),
                event_kind: FaceCheckEventKind::Consume,
                identity_tier: IdentityTier::BiometricOnly,
                is_master: false,
                consumed_fish_id: Some(new_master_peer.clone()),
                peer_is_master: Some(true),
                peer_born_at_ms: Some(4_050_000),
                fragment: frag,
                coarse_region: None,
                occurred_at_ms: 4_050_000,
            }],
        );
        assert_eq!(full_ring.active_fish_len(), MAX_ACTIVE_FISH_RAM);
        assert!(!full_ring.fish_map.contains_key(&victim_actor));
        assert!(full_ring.fish_map.contains_key(&new_master_peer));
        assert!(
            full_ring.fish_map.contains_key(&stalest_third),
            "unrelated stalest fish must not be evicted when bio.fish_id is absorbed"
        );
    }
}
