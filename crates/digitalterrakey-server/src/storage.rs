use digitalterrakey_domain::{
    resolve_fish_winner, AlertSeverity, ArchitectVersionManifest, BioPulseTickEvent,
    BioSnapshotReceipt, BuoyTickState, ConsumedFishRecord, EcosystemKind, EntropyHealth,
    FaceCheckEventKind, FishDietSummary, FishDietWindow, FishProfile, FishWinReason, IdentityTier,
    KrakenAlert, KrakenKind, Lighthouse, LighthouseDropEvent, MaritimeDropKind, OpportunitySignal,
    PingCurrent, PresenceState, PublicPulse, ReefEcosystem, TwoCharFragment, WaterType,
};
use rusqlite::types::ValueRef;
use rusqlite::{params, Connection, OptionalExtension};

pub struct PublicStore {
    conn: Connection,
}

fn parse_fragment(raw: &str) -> TwoCharFragment {
    let mut chars = raw.chars();
    if let (Some(d), Some(a), None) = (chars.next(), chars.next(), chars.next()) {
        if let Ok(frag) = TwoCharFragment::new(d, a) {
            return frag;
        }
    }
    TwoCharFragment::new('0', 'a').expect("valid fallback fragment")
}

impl PublicStore {
    pub fn open(path: &str) -> rusqlite::Result<Self> {
        let conn = if path == ":memory:" {
            Connection::open_in_memory()?
        } else {
            Connection::open(path)?
        };
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA foreign_keys = ON;
             CREATE TABLE IF NOT EXISTS architect_versions (
                 version TEXT PRIMARY KEY,
                 spec_sha256 TEXT NOT NULL,
                 published_at_ms INTEGER NOT NULL,
                 notes TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS buoys (
                 buoy_id TEXT PRIMARY KEY,
                 name TEXT NOT NULL,
                 source_kind TEXT NOT NULL,
                 lat REAL NOT NULL,
                 lon REAL NOT NULL,
                 last_telemetry_json TEXT NOT NULL,
                 last_root_hex TEXT NOT NULL,
                 updated_at_ms INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS geographic_accounts (
                 account_id TEXT PRIMARY KEY,
                 name TEXT NOT NULL,
                 lat REAL NOT NULL,
                 lon REAL NOT NULL,
                 api_key_hash TEXT NOT NULL,
                 enabled INTEGER NOT NULL DEFAULT 1,
                 created_at_ms INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS public_pulses (
                 tick_unix_sec INTEGER PRIMARY KEY,
                 architect_version TEXT NOT NULL,
                 spec_sha256 TEXT NOT NULL,
                 prev_pulse_hash TEXT NOT NULL,
                 buoys_merkle_root TEXT NOT NULL,
                 tide_batch_hash TEXT NOT NULL,
                 pulse_hash TEXT NOT NULL,
                 canonical_bytes_hex TEXT NOT NULL,
                 buoys_leaves_json TEXT NOT NULL,
                 signature_hex TEXT NOT NULL,
                 health_status TEXT NOT NULL,
                 tide_count INTEGER NOT NULL,
                 bio_count INTEGER NOT NULL,
                 maritime_count INTEGER NOT NULL DEFAULT 0,
                 created_at_ms INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS reefs (
                 reef_id TEXT PRIMARY KEY,
                 name TEXT NOT NULL,
                 lat REAL NOT NULL,
                 lon REAL NOT NULL,
                 depth_m REAL NOT NULL,
                 water_type TEXT NOT NULL,
                 ecosystem_kind TEXT NOT NULL,
                 presence_state TEXT NOT NULL,
                 metadata_json TEXT NOT NULL,
                 updated_at_ms INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS opportunity_signals (
                 signal_id TEXT PRIMARY KEY,
                 reef_id TEXT NOT NULL,
                 category TEXT NOT NULL,
                 confidence REAL NOT NULL,
                 detected_at_ms INTEGER NOT NULL,
                 FOREIGN KEY (reef_id) REFERENCES reefs(reef_id)
             );
             CREATE TABLE IF NOT EXISTS lighthouses (
                 lighthouse_id TEXT PRIMARY KEY,
                 name TEXT NOT NULL,
                 port_unlocode TEXT NOT NULL,
                 country_code TEXT NOT NULL,
                 customs_authority TEXT NOT NULL,
                 lat REAL NOT NULL,
                 lon REAL NOT NULL,
                 range_km REAL NOT NULL,
                 last_fragment TEXT NOT NULL,
                 updated_at_ms INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS vessel_arrivals (
                 arrival_id TEXT PRIMARY KEY,
                 lighthouse_id TEXT NOT NULL,
                 port_unlocode TEXT NOT NULL,
                 lat REAL NOT NULL,
                 lon REAL NOT NULL,
                 vessel_ref TEXT NOT NULL,
                 drop_kind TEXT NOT NULL,
                 customs_ref_hash TEXT,
                 payload_digest_hex TEXT NOT NULL,
                 extracted_fragment TEXT NOT NULL,
                 docked_at_ms INTEGER NOT NULL,
                 FOREIGN KEY (lighthouse_id) REFERENCES lighthouses(lighthouse_id)
             );
             CREATE TABLE IF NOT EXISTS bio_snapshot_receipts (
                 receipt_id TEXT PRIMARY KEY,
                 fish_id TEXT NOT NULL,
                 event_kind TEXT NOT NULL,
                 identity_tier TEXT NOT NULL,
                 extracted_fragment TEXT NOT NULL,
                 tick_unix_sec INTEGER NOT NULL,
                 pulse_hash TEXT NOT NULL,
                 occurred_at_ms INTEGER NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_bio_receipts_fish_time ON bio_snapshot_receipts (fish_id, occurred_at_ms DESC);
             CREATE TABLE IF NOT EXISTS fish_registry (
                 fish_id TEXT PRIMARY KEY,
                 is_master INTEGER NOT NULL DEFAULT 0,
                 identity_tier TEXT NOT NULL,
                 born_at_ms INTEGER NOT NULL,
                 merged_into_fish_id TEXT,
                 updated_at_ms INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS fish_consumptions (
                 consumption_id TEXT PRIMARY KEY,
                 winner_fish_id TEXT NOT NULL,
                 consumed_fish_id TEXT NOT NULL,
                 win_reason TEXT NOT NULL,
                 tick_unix_sec INTEGER NOT NULL,
                 pulse_hash TEXT NOT NULL,
                 consumed_at_ms INTEGER NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_fish_consumptions_winner ON fish_consumptions (winner_fish_id, consumed_at_ms DESC);
             CREATE TABLE IF NOT EXISTS kraken_alerts (
                 alert_id TEXT PRIMARY KEY,
                 kind TEXT NOT NULL,
                 severity TEXT NOT NULL,
                 is_simulation INTEGER NOT NULL DEFAULT 0,
                 region_name TEXT NOT NULL,
                 lat REAL NOT NULL,
                 lon REAL NOT NULL,
                 radius_km REAL NOT NULL,
                 summary TEXT NOT NULL,
                 extracted_fragment TEXT NOT NULL,
                 detected_at_ms INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS ping_currents (
                 target_id TEXT PRIMARY KEY,
                 org_group TEXT NOT NULL,
                 url TEXT NOT NULL,
                 lat REAL NOT NULL,
                 lon REAL NOT NULL,
                 is_up INTEGER NOT NULL,
                 rtt_ms REAL NOT NULL,
                 tide_height_index REAL NOT NULL,
                 current_knots REAL NOT NULL,
                 last_fragment TEXT NOT NULL,
                 probed_at_ms INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS api_keys (
                 key_id TEXT PRIMARY KEY,
                 client_name TEXT NOT NULL,
                 key_sha256 TEXT NOT NULL UNIQUE,
                 scopes_json TEXT NOT NULL,
                 enabled INTEGER NOT NULL DEFAULT 1,
                 created_at_ms INTEGER NOT NULL
             );",
        )?;
        Ok(Self { conn })
    }

    pub fn upsert_architect_version(&self, m: &ArchitectVersionManifest) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO architect_versions (version, spec_sha256, published_at_ms, notes)
             VALUES (?1, ?2, ?3, ?4)",
            params![m.version, m.spec_sha256, m.published_at_ms, m.notes],
        )?;
        Ok(())
    }

    pub fn list_architect_versions(&self) -> rusqlite::Result<Vec<ArchitectVersionManifest>> {
        let mut stmt = self.conn.prepare(
            "SELECT version, spec_sha256, published_at_ms, notes
             FROM architect_versions ORDER BY published_at_ms ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(ArchitectVersionManifest {
                version: r.get(0)?,
                spec_sha256: r.get(1)?,
                published_at_ms: r.get(2)?,
                notes: r.get(3)?,
            })
        })?;
        rows.collect()
    }

    pub fn upsert_buoy(&self, b: &BuoyTickState) -> rusqlite::Result<()> {
        let kind = serde_json::to_string(&b.source_kind).unwrap_or_default();
        let meta = serde_json::to_string(b).unwrap_or_default();
        self.conn.execute(
            "INSERT INTO buoys (buoy_id, name, source_kind, lat, lon, last_telemetry_json, last_root_hex, updated_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(buoy_id) DO UPDATE SET
               last_telemetry_json = excluded.last_telemetry_json,
               last_root_hex = excluded.last_root_hex,
               updated_at_ms = excluded.updated_at_ms
             WHERE excluded.updated_at_ms >= buoys.updated_at_ms",
            params![
                b.buoy_id,
                b.name,
                kind,
                b.lat,
                b.lon,
                meta,
                b.root_hex,
                b.last_observed_at_ms
            ],
        )?;
        Ok(())
    }

    pub fn insert_public_pulse(
        &self,
        p: &PublicPulse,
        leaves: &[BuoyTickState],
    ) -> rusqlite::Result<()> {
        let leaves_json = serde_json::to_string(leaves).unwrap_or_else(|_| "[]".into());
        let health =
            serde_json::to_string(&p.health_status).unwrap_or_else(|_| "\"degraded\"".into());
        self.conn.execute(
            "INSERT OR REPLACE INTO public_pulses (
                 tick_unix_sec, architect_version, spec_sha256, prev_pulse_hash, buoys_merkle_root,
                 tide_batch_hash, pulse_hash, canonical_bytes_hex, buoys_leaves_json,
                 signature_hex, health_status, tide_count, bio_count, maritime_count, created_at_ms
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
            params![
                p.tick_unix_sec,
                p.architect_version,
                p.spec_sha256,
                p.prev_pulse_hash,
                p.buoys_merkle_root,
                p.tide_batch_hash,
                p.pulse_hash,
                p.canonical_bytes_hex,
                leaves_json,
                p.signature_hex,
                health,
                p.tide_count,
                p.bio_count,
                p.maritime_count,
                p.tick_unix_sec * 1000
            ],
        )?;
        Ok(())
    }

    pub fn get_latest_pulse(&self) -> rusqlite::Result<Option<PublicPulse>> {
        let mut stmt = self.conn.prepare(
            "SELECT tick_unix_sec, architect_version, spec_sha256, prev_pulse_hash, buoys_merkle_root,
                    tide_batch_hash, pulse_hash, canonical_bytes_hex, signature_hex,
                    health_status, tide_count, bio_count, maritime_count
             FROM public_pulses ORDER BY tick_unix_sec DESC LIMIT 1",
        )?;
        stmt.query_row([], Self::row_to_pulse).optional()
    }

    pub fn get_pulse_and_leaves(
        &self,
        tick: i64,
    ) -> rusqlite::Result<Option<(PublicPulse, Vec<BuoyTickState>)>> {
        let mut stmt = self.conn.prepare(
            "SELECT tick_unix_sec, architect_version, spec_sha256, prev_pulse_hash, buoys_merkle_root,
                    tide_batch_hash, pulse_hash, canonical_bytes_hex, signature_hex,
                    health_status, tide_count, bio_count, maritime_count, buoys_leaves_json
             FROM public_pulses WHERE tick_unix_sec = ?1",
        )?;
        stmt.query_row(params![tick], |r| {
            let pulse = Self::row_to_pulse(r)?;
            let leaves_json: String = r.get(13)?;
            let leaves: Vec<BuoyTickState> = serde_json::from_str(&leaves_json).unwrap_or_default();
            Ok((pulse, leaves))
        })
        .optional()
    }

    fn row_to_pulse(r: &rusqlite::Row<'_>) -> rusqlite::Result<PublicPulse> {
        let health_str: String = r.get(9)?;
        let health_status: EntropyHealth =
            serde_json::from_str(&health_str).unwrap_or(EntropyHealth::Degraded);
        Ok(PublicPulse {
            tick_unix_sec: r.get(0)?,
            architect_version: r.get(1)?,
            spec_sha256: r.get(2)?,
            prev_pulse_hash: r.get(3)?,
            buoys_merkle_root: r.get(4)?,
            tide_batch_hash: r.get(5)?,
            pulse_hash: r.get(6)?,
            canonical_bytes_hex: r.get(7)?,
            signature_hex: r.get(8)?,
            health_status,
            tide_count: r.get(10)?,
            bio_count: r.get(11)?,
            maritime_count: r.get(12)?,
        })
    }

    pub fn upsert_geographic_account(
        &self,
        account_id: &str,
        name: &str,
        lat: f64,
        lon: f64,
        api_key_hash: &str,
    ) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO geographic_accounts (account_id, name, lat, lon, api_key_hash, enabled, created_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, 1, 0)",
            params![account_id, name, lat, lon, api_key_hash],
        )?;
        Ok(())
    }

    pub fn find_geographic_account_by_key_hash(
        &self,
        api_key_hash: &str,
    ) -> rusqlite::Result<Option<(String, f64, f64)>> {
        self.conn
            .query_row(
                "SELECT account_id, lat, lon FROM geographic_accounts WHERE api_key_hash = ?1 AND enabled = 1",
                params![api_key_hash],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn upsert_probed_reef(
        &self,
        place_id: &str,
        name: &str,
        lat: f64,
        lon: f64,
        has_website: bool,
        has_app: bool,
        now_ms: i64,
    ) -> rusqlite::Result<PresenceState> {
        let presence = if has_website || has_app {
            PresenceState::PhysicalAndDigital
        } else {
            PresenceState::PhysicalOnly
        };
        let presence_s =
            serde_json::to_string(&presence).unwrap_or_else(|_| "\"physical_only\"".into());
        self.conn.execute(
            "INSERT INTO reefs (reef_id, name, lat, lon, depth_m, water_type, ecosystem_kind, presence_state, metadata_json, updated_at_ms)
             VALUES (?1, ?2, ?3, ?4, 10.0, '\"freshwater\"', '\"coral_reef\"', ?5, '{}', ?6)
             ON CONFLICT(reef_id) DO UPDATE SET
               name = excluded.name,
               presence_state = excluded.presence_state,
               updated_at_ms = excluded.updated_at_ms",
            params![place_id, name, lat, lon, presence_s, now_ms],
        )?;
        if presence == PresenceState::PhysicalOnly {
            self.conn.execute(
                "INSERT OR IGNORE INTO opportunity_signals (signal_id, reef_id, category, confidence, detected_at_ms)
                 VALUES (?1, ?2, 'missing_website', 0.95, ?3)",
                params![format!("opp-{place_id}-web"), place_id, now_ms],
            )?;
        }
        Ok(presence)
    }

    pub fn list_reefs(
        &self,
        water: Option<WaterType>,
        kind: Option<EcosystemKind>,
        presence: Option<PresenceState>,
    ) -> rusqlite::Result<Vec<ReefEcosystem>> {
        let mut stmt = self.conn.prepare(
            "SELECT reef_id, name, lat, lon, depth_m, water_type, ecosystem_kind, presence_state, updated_at_ms
             FROM reefs ORDER BY updated_at_ms DESC",
        )?;
        let all: Vec<ReefEcosystem> = stmt
            .query_map([], |r| {
                let reef_id: String = r.get(0)?;
                let wt: WaterType =
                    serde_json::from_str(&r.get::<_, String>(5)?).unwrap_or(WaterType::Saltwater);
                let ek: EcosystemKind = serde_json::from_str(&r.get::<_, String>(6)?)
                    .unwrap_or(EcosystemKind::CoralReef);
                let ps: PresenceState = serde_json::from_str(&r.get::<_, String>(7)?)
                    .unwrap_or(PresenceState::PhysicalAndDigital);
                Ok(ReefEcosystem {
                    reef_id,
                    name: r.get(1)?,
                    lat: r.get(2)?,
                    lon: r.get(3)?,
                    depth_m: r.get(4)?,
                    water_type: wt,
                    ecosystem_kind: ek,
                    presence_state: ps,
                    opportunity_signals: Vec::new(),
                    updated_at_ms: r.get(8)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;

        let mut filtered = Vec::new();
        for mut reef in all {
            if water.is_some_and(|w| w != reef.water_type)
                || kind.is_some_and(|k| k != reef.ecosystem_kind)
                || presence.is_some_and(|p| p != reef.presence_state)
            {
                continue;
            }
            let mut sig_stmt = self.conn.prepare(
                "SELECT signal_id, reef_id, category, confidence, detected_at_ms
                 FROM opportunity_signals WHERE reef_id = ?1",
            )?;
            reef.opportunity_signals = sig_stmt
                .query_map(params![&reef.reef_id], |s| {
                    Ok(OpportunitySignal {
                        signal_id: s.get(0)?,
                        reef_id: s.get(1)?,
                        category: s.get(2)?,
                        confidence: s.get(3)?,
                        detected_at_ms: s.get(4)?,
                    })
                })?
                .collect::<rusqlite::Result<_>>()?;
            filtered.push(reef);
        }
        Ok(filtered)
    }

    pub fn upsert_lighthouse(&self, lh: &Lighthouse) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO lighthouses (lighthouse_id, name, port_unlocode, country_code, customs_authority, lat, lon, range_km, last_fragment, updated_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
             ON CONFLICT(lighthouse_id) DO UPDATE SET
               last_fragment = excluded.last_fragment,
               updated_at_ms = excluded.updated_at_ms
             WHERE excluded.updated_at_ms >= lighthouses.updated_at_ms",
            params![
                lh.lighthouse_id,
                lh.name,
                lh.port_unlocode,
                lh.country_code,
                lh.customs_authority,
                lh.lat,
                lh.lon,
                lh.range_km,
                lh.last_fragment.as_str(),
                lh.updated_at_ms
            ],
        )?;
        Ok(())
    }

    fn row_to_lighthouse(r: &rusqlite::Row<'_>) -> rusqlite::Result<Lighthouse> {
        let frag_s: String = r.get(8)?;
        Ok(Lighthouse {
            lighthouse_id: r.get(0)?,
            name: r.get(1)?,
            port_unlocode: r.get(2)?,
            country_code: r.get(3)?,
            customs_authority: r.get(4)?,
            lat: r.get(5)?,
            lon: r.get(6)?,
            range_km: r.get(7)?,
            last_fragment: parse_fragment(&frag_s),
            updated_at_ms: r.get(9)?,
        })
    }

    pub fn list_lighthouses(&self) -> rusqlite::Result<Vec<Lighthouse>> {
        let mut stmt = self.conn.prepare(
            "SELECT lighthouse_id, name, port_unlocode, country_code, customs_authority, lat, lon, range_km, last_fragment, updated_at_ms
             FROM lighthouses ORDER BY lighthouse_id ASC",
        )?;
        let rows = stmt.query_map([], Self::row_to_lighthouse)?;
        rows.collect()
    }

    pub fn get_lighthouse(&self, lighthouse_id: &str) -> rusqlite::Result<Option<Lighthouse>> {
        let mut stmt = self.conn.prepare(
            "SELECT lighthouse_id, name, port_unlocode, country_code, customs_authority, lat, lon, range_km, last_fragment, updated_at_ms
             FROM lighthouses WHERE lighthouse_id = ?1",
        )?;
        stmt.query_row(params![lighthouse_id], Self::row_to_lighthouse)
            .optional()
    }

    pub fn record_vessel_arrival(&self, ev: &LighthouseDropEvent) -> rusqlite::Result<()> {
        let kind_s =
            serde_json::to_string(&ev.drop_kind).unwrap_or_else(|_| "\"vessel_arrival\"".into());
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "INSERT OR REPLACE INTO vessel_arrivals (
                 arrival_id, lighthouse_id, port_unlocode, lat, lon, vessel_ref,
                 drop_kind, customs_ref_hash, payload_digest_hex, extracted_fragment, docked_at_ms
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                ev.arrival_id,
                ev.lighthouse_id,
                ev.port_unlocode,
                ev.lat,
                ev.lon,
                ev.vessel_ref,
                kind_s,
                ev.customs_ref_hash,
                ev.payload_digest_hex,
                ev.fragment.as_str(),
                ev.docked_at_ms
            ],
        )?;
        tx.execute(
            "UPDATE lighthouses SET last_fragment = ?1, updated_at_ms = ?2
             WHERE lighthouse_id = ?3 AND updated_at_ms <= ?2",
            params![ev.fragment.as_str(), ev.docked_at_ms, ev.lighthouse_id],
        )?;
        tx.commit()
    }

    pub fn list_lighthouse_arrivals(
        &self,
        lighthouse_id: &str,
        limit: usize,
    ) -> rusqlite::Result<Vec<LighthouseDropEvent>> {
        let mut stmt = self.conn.prepare(
            "SELECT arrival_id, lighthouse_id, port_unlocode, lat, lon, vessel_ref,
                    drop_kind, customs_ref_hash, payload_digest_hex, extracted_fragment, docked_at_ms
             FROM vessel_arrivals WHERE lighthouse_id = ?1 ORDER BY docked_at_ms DESC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![lighthouse_id, limit as i64], |r| {
            let dk: MaritimeDropKind = serde_json::from_str(&r.get::<_, String>(6)?)
                .unwrap_or(MaritimeDropKind::VesselArrival);
            let f_s: String = r.get(9)?;
            Ok(LighthouseDropEvent {
                arrival_id: r.get(0)?,
                lighthouse_id: r.get(1)?,
                port_unlocode: r.get(2)?,
                lat: r.get(3)?,
                lon: r.get(4)?,
                vessel_ref: r.get(5)?,
                drop_kind: dk,
                customs_ref_hash: r.get(7)?,
                payload_digest_hex: r.get(8)?,
                fragment: parse_fragment(&f_s),
                docked_at_ms: r.get(10)?,
            })
        })?;
        rows.collect()
    }

    pub fn record_bio_snapshot_receipt(&self, r: &BioSnapshotReceipt) -> rusqlite::Result<()> {
        let kind_s =
            serde_json::to_string(&r.event_kind).unwrap_or_else(|_| "\"heartbeat\"".into());
        let tier_s =
            serde_json::to_string(&r.identity_tier).unwrap_or_else(|_| "\"unverified\"".into());
        self.conn.execute(
            "INSERT OR IGNORE INTO bio_snapshot_receipts (
                 receipt_id, fish_id, event_kind, identity_tier, extracted_fragment,
                 tick_unix_sec, pulse_hash, occurred_at_ms
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                r.receipt_id,
                r.fish_id,
                kind_s,
                tier_s,
                r.extracted_fragment.as_str(),
                r.tick_unix_sec,
                r.pulse_hash,
                r.occurred_at_ms
            ],
        )?;
        Ok(())
    }

    pub fn list_fish_snapshots(
        &self,
        fish_id: &str,
        from_ms: Option<i64>,
        to_ms: Option<i64>,
        identity_tier: Option<IdentityTier>,
    ) -> rusqlite::Result<Vec<BioSnapshotReceipt>> {
        let tier_filter = identity_tier
            .map(|t| serde_json::to_string(&t).unwrap_or_else(|_| "\"unverified\"".into()));
        let mut stmt = self.conn.prepare(
            "SELECT receipt_id, fish_id, event_kind, identity_tier, extracted_fragment,
                    tick_unix_sec, pulse_hash, occurred_at_ms
             FROM bio_snapshot_receipts
             WHERE fish_id = ?1
               AND (?2 IS NULL OR occurred_at_ms >= ?2)
               AND (?3 IS NULL OR occurred_at_ms <= ?3)
               AND (?4 IS NULL OR identity_tier = ?4)
             ORDER BY occurred_at_ms DESC
             LIMIT 200",
        )?;
        let rows = stmt.query_map(params![fish_id, from_ms, to_ms, tier_filter], |r| {
            let kind: FaceCheckEventKind = serde_json::from_str(&r.get::<_, String>(2)?)
                .unwrap_or(FaceCheckEventKind::Heartbeat);
            let tier: IdentityTier = serde_json::from_str(&r.get::<_, String>(3)?)
                .unwrap_or(IdentityTier::Unverified);
            let f_s: String = r.get(4)?;
            Ok(BioSnapshotReceipt {
                receipt_id: r.get(0)?,
                fish_id: r.get(1)?,
                event_kind: kind,
                identity_tier: tier,
                extracted_fragment: parse_fragment(&f_s),
                tick_unix_sec: r.get(5)?,
                pulse_hash: r.get(6)?,
                occurred_at_ms: r.get(7)?,
            })
        })?;
        rows.collect()
    }

    pub fn upsert_fish_birth_or_heartbeat(&self, bio: &BioPulseTickEvent) -> rusqlite::Result<()> {
        let tier_s =
            serde_json::to_string(&bio.identity_tier).unwrap_or_else(|_| "\"unverified\"".into());
        self.conn.execute(
            "INSERT INTO fish_registry (fish_id, is_master, identity_tier, born_at_ms, merged_into_fish_id, updated_at_ms)
             VALUES (?1, ?2, ?3, ?4, NULL, ?4)
             ON CONFLICT(fish_id) DO UPDATE SET
               is_master = MAX(fish_registry.is_master, excluded.is_master),
               identity_tier = excluded.identity_tier,
               born_at_ms = MIN(fish_registry.born_at_ms, excluded.born_at_ms),
               updated_at_ms = excluded.updated_at_ms",
            params![bio.fish_id, i64::from(bio.is_master), tier_s, bio.occurred_at_ms],
        )?;
        Ok(())
    }

    fn resolve_canonical_fish_id(&self, fish_id: &str) -> rusqlite::Result<String> {
        let mut current = fish_id.to_string();
        for _ in 0..16 {
            let parent: Option<Option<String>> = self
                .conn
                .query_row(
                    "SELECT merged_into_fish_id FROM fish_registry WHERE fish_id = ?1",
                    params![&current],
                    |r| r.get(0),
                )
                .optional()?;
            match parent.flatten() {
                Some(next) if next != current => current = next,
                _ => break,
            }
        }
        Ok(current)
    }

    pub fn apply_fish_consumption(
        &self,
        bio: &BioPulseTickEvent,
        tick_unix_sec: i64,
        pulse_hash: &str,
    ) -> rusqlite::Result<Option<ConsumedFishRecord>> {
        let Some(ref peer_id) = bio.consumed_fish_id else {
            return Ok(None);
        };
        let tx = self.conn.unchecked_transaction()?;

        let tier_s =
            serde_json::to_string(&bio.identity_tier).unwrap_or_else(|_| "\"unverified\"".into());
        tx.execute(
            "INSERT INTO fish_registry (fish_id, is_master, identity_tier, born_at_ms, merged_into_fish_id, updated_at_ms)
             VALUES (?1, ?2, ?3, ?4, NULL, ?4)
             ON CONFLICT(fish_id) DO UPDATE SET
               is_master = MAX(fish_registry.is_master, excluded.is_master),
               identity_tier = excluded.identity_tier,
               born_at_ms = MIN(fish_registry.born_at_ms, excluded.born_at_ms),
               updated_at_ms = excluded.updated_at_ms",
            params![bio.fish_id, i64::from(bio.is_master), tier_s, bio.occurred_at_ms],
        )?;

        let peer_born = bio.peer_born_at_ms.unwrap_or(bio.occurred_at_ms);
        let peer_master = bio.peer_is_master.unwrap_or(false);
        tx.execute(
            "INSERT OR IGNORE INTO fish_registry (fish_id, is_master, identity_tier, born_at_ms, merged_into_fish_id, updated_at_ms)
             VALUES (?1, ?2, '\"unverified\"', ?3, NULL, ?4)",
            params![peer_id, i64::from(peer_master), peer_born, bio.occurred_at_ms],
        )?;
        if bio.peer_is_master == Some(true) {
            tx.execute(
                "UPDATE fish_registry SET is_master = 1 WHERE fish_id = ?1",
                params![peer_id],
            )?;
        }

        let resolve = |start: &str| -> rusqlite::Result<String> {
            let mut current = start.to_string();
            for _ in 0..16 {
                let parent: Option<Option<String>> = tx
                    .query_row(
                        "SELECT merged_into_fish_id FROM fish_registry WHERE fish_id = ?1",
                        params![&current],
                        |r| r.get(0),
                    )
                    .optional()?;
                match parent.flatten() {
                    Some(next) if next != current => current = next,
                    _ => break,
                }
            }
            Ok(current)
        };

        let a_id = resolve(&bio.fish_id)?;
        let b_id = resolve(peer_id)?;
        if a_id == b_id {
            tx.commit()?;
            return Ok(None);
        }

        let (a_master, a_born): (i64, i64) = tx.query_row(
            "SELECT is_master, born_at_ms FROM fish_registry WHERE fish_id = ?1",
            params![&a_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let (b_master, b_born): (i64, i64) = tx.query_row(
            "SELECT is_master, born_at_ms FROM fish_registry WHERE fish_id = ?1",
            params![&b_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;

        let (winner, loser, reason) = resolve_fish_winner(
            (&a_id, a_master != 0, a_born),
            (&b_id, b_master != 0, b_born),
        );

        tx.execute(
            "UPDATE fish_registry SET merged_into_fish_id = ?1, updated_at_ms = ?2 WHERE fish_id = ?3",
            params![winner, bio.occurred_at_ms, loser],
        )?;
        // Flatten any fish previously merged into `loser` so lineage stays depth-1
        tx.execute(
            "UPDATE fish_registry SET merged_into_fish_id = ?1, updated_at_ms = ?2 WHERE merged_into_fish_id = ?3",
            params![winner, bio.occurred_at_ms, loser],
        )?;
        // Re-point any fish previously absorbed by `loser` directly to `winner`
        tx.execute(
            "UPDATE fish_consumptions SET winner_fish_id = ?1 WHERE winner_fish_id = ?2",
            params![winner, loser],
        )?;

        let reason_s =
            serde_json::to_string(&reason).unwrap_or_else(|_| "\"age_precedence\"".into());
        let w_short = &winner[..winner.len().min(8)];
        let l_short = &loser[..loser.len().min(8)];
        let rec = ConsumedFishRecord {
            consumption_id: format!("eat-{tick_unix_sec}-{w_short}-{l_short}"),
            winner_fish_id: winner.to_string(),
            consumed_fish_id: loser.to_string(),
            win_reason: reason,
            tick_unix_sec,
            pulse_hash: pulse_hash.to_string(),
            consumed_at_ms: bio.occurred_at_ms,
        };
        tx.execute(
            "INSERT OR IGNORE INTO fish_consumptions (
                 consumption_id, winner_fish_id, consumed_fish_id, win_reason,
                 tick_unix_sec, pulse_hash, consumed_at_ms
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                rec.consumption_id,
                rec.winner_fish_id,
                rec.consumed_fish_id,
                reason_s,
                rec.tick_unix_sec,
                rec.pulse_hash,
                rec.consumed_at_ms
            ],
        )?;
        tx.commit()?;
        Ok(Some(rec))
    }

    pub fn get_fish_profile(
        &self,
        requested_fish_id: &str,
        window: FishDietWindow,
        now_ms: i64,
        from_ms: Option<i64>,
        to_ms: Option<i64>,
    ) -> rusqlite::Result<Option<FishProfile>> {
        let canonical = self.resolve_canonical_fish_id(requested_fish_id)?;
        let row: Option<(i64, String, i64)> = self
            .conn
            .query_row(
                "SELECT is_master, identity_tier, born_at_ms FROM fish_registry WHERE fish_id = ?1",
                params![&canonical],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;
        let Some((is_master_i, tier_s, born_at_ms)) = row else {
            return Ok(None);
        };
        let identity_tier: IdentityTier =
            serde_json::from_str(&tier_s).unwrap_or(IdentityTier::Unverified);

        let mut c_stmt = self.conn.prepare(
            "SELECT consumption_id, winner_fish_id, consumed_fish_id, win_reason, tick_unix_sec, pulse_hash, consumed_at_ms
             FROM fish_consumptions WHERE winner_fish_id = ?1 ORDER BY consumed_at_ms DESC",
        )?;
        let consumed_fish: Vec<ConsumedFishRecord> = c_stmt
            .query_map(params![&canonical], |r| {
                let wr: FishWinReason = serde_json::from_str(&r.get::<_, String>(3)?)
                    .unwrap_or(FishWinReason::AgePrecedence);
                Ok(ConsumedFishRecord {
                    consumption_id: r.get(0)?,
                    winner_fish_id: r.get(1)?,
                    consumed_fish_id: r.get(2)?,
                    win_reason: wr,
                    tick_unix_sec: r.get(4)?,
                    pulse_hash: r.get(5)?,
                    consumed_at_ms: r.get(6)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;

        let w_to = to_ms.unwrap_or(now_ms);
        let w_from = from_ms.unwrap_or_else(|| w_to - window.duration_ms());

        let mut family_ids = vec![canonical.clone()];
        for c in &consumed_fish {
            if !family_ids.contains(&c.consumed_fish_id) {
                family_ids.push(c.consumed_fish_id.clone());
            }
        }

        let mut verifications = Vec::new();
        for fid in &family_ids {
            let mut snaps = self.list_fish_snapshots(fid, Some(w_from), Some(w_to), None)?;
            verifications.append(&mut snaps);
        }
        verifications.sort_by_key(|a| std::cmp::Reverse(a.occurred_at_ms));

        Ok(Some(FishProfile {
            fish_id: canonical.clone(),
            resolved_from_fish_id: if canonical != requested_fish_id {
                Some(requested_fish_id.to_string())
            } else {
                None
            },
            is_master: is_master_i != 0,
            identity_tier,
            born_at_ms,
            consumed_fish,
            diet: FishDietSummary {
                window,
                from_ms: w_from,
                to_ms: w_to,
                total_verifications: verifications.len(),
                verifications,
            },
        }))
    }

    pub fn record_kraken_alert(&self, a: &KrakenAlert) -> rusqlite::Result<()> {
        let kind_s = serde_json::to_string(&a.kind).unwrap_or_else(|_| "\"honeypot_trip\"".into());
        let sev_s = serde_json::to_string(&a.severity).unwrap_or_else(|_| "\"medium\"".into());
        self.conn.execute(
            "INSERT OR REPLACE INTO kraken_alerts (
                 alert_id, kind, severity, is_simulation, region_name, lat, lon,
                 radius_km, summary, extracted_fragment, detected_at_ms
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                a.alert_id,
                kind_s,
                sev_s,
                i64::from(a.is_simulation),
                a.region_name,
                a.lat,
                a.lon,
                a.radius_km,
                a.summary,
                a.fragment.as_str(),
                a.detected_at_ms
            ],
        )?;
        Ok(())
    }

    pub fn list_kraken_alerts(
        &self,
        severity: Option<AlertSeverity>,
        include_simulations: bool,
    ) -> rusqlite::Result<Vec<KrakenAlert>> {
        let sev_filter =
            severity.map(|s| serde_json::to_string(&s).unwrap_or_else(|_| "\"medium\"".into()));
        let mut stmt = self.conn.prepare(
            "SELECT alert_id, kind, severity, is_simulation, region_name, lat, lon,
                    radius_km, summary, extracted_fragment, detected_at_ms
             FROM kraken_alerts
             WHERE (?1 = 1 OR is_simulation = 0)
               AND (?2 IS NULL OR severity = ?2)
             ORDER BY detected_at_ms DESC
             LIMIT 100",
        )?;
        let rows = stmt.query_map(params![i64::from(include_simulations), sev_filter], |r| {
            let kind: KrakenKind =
                serde_json::from_str(&r.get::<_, String>(1)?).unwrap_or(KrakenKind::HoneypotTrip);
            let sev: AlertSeverity =
                serde_json::from_str(&r.get::<_, String>(2)?).unwrap_or(AlertSeverity::Medium);
            let f_s: String = r.get(9)?;
            Ok(KrakenAlert {
                alert_id: r.get(0)?,
                kind,
                severity: sev,
                is_simulation: r.get::<_, i64>(3)? != 0,
                region_name: r.get(4)?,
                lat: r.get(5)?,
                lon: r.get(6)?,
                radius_km: r.get(7)?,
                summary: r.get(8)?,
                fragment: parse_fragment(&f_s),
                detected_at_ms: r.get(10)?,
            })
        })?;
        rows.collect()
    }

    pub fn upsert_ping_current(&self, p: &PingCurrent) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO ping_currents (target_id, org_group, url, lat, lon, is_up, rtt_ms, tide_height_index, current_knots, last_fragment, probed_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(target_id) DO UPDATE SET
               is_up = excluded.is_up,
               rtt_ms = excluded.rtt_ms,
               tide_height_index = excluded.tide_height_index,
               current_knots = excluded.current_knots,
               last_fragment = excluded.last_fragment,
               probed_at_ms = excluded.probed_at_ms",
            params![
                p.target_id,
                p.org_group,
                p.url,
                p.lat,
                p.lon,
                i64::from(p.is_up),
                p.rtt_ms,
                p.tide_height_index,
                p.current_knots,
                p.fragment.as_str(),
                p.probed_at_ms
            ],
        )?;
        Ok(())
    }

    pub fn list_ping_currents(&self) -> rusqlite::Result<Vec<PingCurrent>> {
        let mut stmt = self.conn.prepare(
            "SELECT target_id, org_group, url, lat, lon, is_up, rtt_ms, tide_height_index, current_knots, last_fragment, probed_at_ms
             FROM ping_currents ORDER BY rtt_ms DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            let f_s: String = r.get(9)?;
            Ok(PingCurrent {
                target_id: r.get(0)?,
                org_group: r.get(1)?,
                url: r.get(2)?,
                lat: r.get(3)?,
                lon: r.get(4)?,
                is_up: r.get::<_, i64>(5)? != 0,
                rtt_ms: r.get(6)?,
                tide_height_index: r.get(7)?,
                current_knots: r.get(8)?,
                fragment: parse_fragment(&f_s),
                probed_at_ms: r.get(10)?,
            })
        })?;
        rows.collect()
    }

    pub fn insert_api_key_hash(
        &self,
        key_id: &str,
        client_name: &str,
        key_sha256: &str,
        scopes: &[String],
        created_at_ms: i64,
    ) -> rusqlite::Result<()> {
        let scopes_json = serde_json::to_string(scopes).unwrap_or_else(|_| "[]".into());
        self.conn.execute(
            "INSERT INTO api_keys (key_id, client_name, key_sha256, scopes_json, enabled, created_at_ms)
             VALUES (?1, ?2, ?3, ?4, 1, ?5)",
            params![key_id, client_name, key_sha256, scopes_json, created_at_ms],
        )?;
        Ok(())
    }

    pub fn find_api_key_scopes(&self, key_sha256: &str) -> rusqlite::Result<Option<Vec<String>>> {
        let raw: Option<String> = self
            .conn
            .query_row(
                "SELECT scopes_json FROM api_keys WHERE key_sha256 = ?1 AND enabled = 1",
                params![key_sha256],
                |r| r.get(0),
            )
            .optional()?;
        Ok(raw.map(|s| serde_json::from_str(&s).unwrap_or_default()))
    }

    pub fn dump_all_table_text_for_audit(&self) -> rusqlite::Result<String> {
        let mut dump = String::new();
        for table in [
            "architect_versions",
            "buoys",
            "geographic_accounts",
            "public_pulses",
            "reefs",
            "opportunity_signals",
            "lighthouses",
            "vessel_arrivals",
            "bio_snapshot_receipts",
            "fish_registry",
            "fish_consumptions",
            "kraken_alerts",
            "ping_currents",
            "api_keys",
        ] {
            let sql = format!("SELECT * FROM {table}");
            let mut stmt = self.conn.prepare(&sql)?;
            let cols = stmt.column_count();
            let mut rows = stmt.query([])?;
            while let Some(row) = rows.next()? {
                for i in 0..cols {
                    if let Ok(val) = row.get_ref(i) {
                        match val {
                            ValueRef::Null => dump.push_str("NULL "),
                            ValueRef::Integer(v) => {
                                dump.push_str(&v.to_string());
                                dump.push(' ');
                            }
                            ValueRef::Real(v) => {
                                dump.push_str(&v.to_string());
                                dump.push(' ');
                            }
                            ValueRef::Text(b) => {
                                dump.push_str(&String::from_utf8_lossy(b));
                                dump.push(' ');
                            }
                            ValueRef::Blob(b) => {
                                dump.push_str(&hex::encode(b));
                                dump.push(' ');
                            }
                        }
                    }
                }
            }
        }
        Ok(dump)
    }
}
