use crate::state::sha256_hex;
use digitalterrakey_crypto::{architect_v1_spec_sha256_hex, verify_catalog_bytes, BeaconSigner};
use digitalterrakey_domain::{
    BuoyOrigin, BuoySourceKind, CatalogPayload, EcosystemTaxonomy, FishSchoolSpec, FishSpeciesSpec,
    Lighthouse, SensorCatalogEntry, SignedCatalogManifest, StreamBasinSpec, TwoCharFragment,
    WaterBodyKind, WaterType, WorldGenesis, ARCHITECT_VERSION, DTK_CATALOG_VERSION,
};
use digitalterrakey_ingestors::{
    seed_default_buoys, seed_default_lighthouses, seed_default_ping_targets,
};
use rusqlite::{params, Connection, OptionalExtension, Transaction};
use std::collections::HashSet;
use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

const MIGRATION_0001_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS world_genesis (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    world_id TEXT NOT NULL,
    architect_version TEXT NOT NULL,
    catalog_version TEXT NOT NULL,
    spec_sha256 TEXT NOT NULL,
    genesis_unix_sec INTEGER NOT NULL,
    beacon_pubkey_hex TEXT NOT NULL,
    created_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS catalog_buoys (
    buoy_id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    source_kind TEXT NOT NULL,
    lat REAL NOT NULL,
    lon REAL NOT NULL,
    updated_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS catalog_lighthouses (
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

CREATE TABLE IF NOT EXISTS taxonomy_ecosystems (
    ecosystem_id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    water_type TEXT NOT NULL,
    description TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS taxonomy_fish_species (
    species_id TEXT PRIMARY KEY,
    display_name TEXT NOT NULL,
    color_hex TEXT NOT NULL,
    is_master_tier INTEGER NOT NULL,
    requires_kyc INTEGER NOT NULL,
    base_speed REAL NOT NULL
);

CREATE TABLE IF NOT EXISTS taxonomy_schools (
    school_id TEXT PRIMARY KEY,
    region_name TEXT NOT NULL,
    water_type TEXT NOT NULL,
    center_lat REAL NOT NULL,
    center_lon REAL NOT NULL,
    radius_km REAL NOT NULL
);

CREATE TABLE IF NOT EXISTS catalog_basins (
    basin_id TEXT PRIMARY KEY,
    display_name TEXT NOT NULL,
    kind TEXT NOT NULL,
    expected_hz REAL NOT NULL,
    approx_lat REAL,
    approx_lon REAL,
    approx_country TEXT,
    created_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS catalog_sensors (
    sensor_id TEXT PRIMARY KEY,
    sensor_kind TEXT NOT NULL,
    label TEXT NOT NULL,
    lat REAL NOT NULL,
    lon REAL NOT NULL
);

CREATE TABLE IF NOT EXISTS catalog_access_control (
    key_id TEXT PRIMARY KEY,
    client_name TEXT NOT NULL,
    key_sha256 TEXT NOT NULL UNIQUE,
    scopes_json TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT 1,
    revoked_at_ms INTEGER,
    created_at_ms INTEGER NOT NULL
);
"#;

const MIGRATIONS: &[(i64, &str, &str)] = &[(1, "0001_structural_catalog_v1", MIGRATION_0001_SQL)];

/// Errors returned by [`DtkCatalogStore`] operations and catalog signature verification.
#[derive(Debug)]
pub enum CatalogError {
    Sqlite(rusqlite::Error),
    MigrationChecksumMismatch {
        version: i64,
        name: String,
        expected_sha256: String,
        actual_sha256: String,
    },
    UnsupportedSchemaVersion {
        found: i64,
        max_supported: i64,
    },
    BeaconKeyMismatch {
        expected_world_id: String,
        stored_world_id: String,
        expected_pubkey_hex: String,
        stored_pubkey_hex: String,
    },
    InvalidSignature(String),
    InvalidInput(String),
}

impl fmt::Display for CatalogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sqlite(err) => write!(f, "catalog sqlite error: {err}"),
            Self::MigrationChecksumMismatch {
                version,
                name,
                expected_sha256,
                actual_sha256,
            } => write!(
                f,
                "catalog migration checksum mismatch for v{version} ({name}): expected {expected_sha256}, found {actual_sha256}"
            ),
            Self::UnsupportedSchemaVersion {
                found,
                max_supported,
            } => write!(
                f,
                "unsupported catalog schema version v{found} (max supported: v{max_supported})"
            ),
            Self::BeaconKeyMismatch {
                expected_world_id,
                stored_world_id,
                expected_pubkey_hex,
                stored_pubkey_hex,
            } => write!(
                f,
                "ERR_BEACON_KEY_MISMATCH: expected world={expected_world_id} pubkey={expected_pubkey_hex}, found world={stored_world_id} pubkey={stored_pubkey_hex}"
            ),
            Self::InvalidSignature(reason) => write!(f, "invalid catalog signature: {reason}"),
            Self::InvalidInput(reason) => write!(f, "invalid catalog input: {reason}"),
        }
    }
}

impl std::error::Error for CatalogError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sqlite(err) => Some(err),
            _ => None,
        }
    }
}

impl From<rusqlite::Error> for CatalogError {
    fn from(err: rusqlite::Error) -> Self {
        Self::Sqlite(err)
    }
}

impl From<digitalterrakey_crypto::CryptoError> for CatalogError {
    fn from(err: digitalterrakey_crypto::CryptoError) -> Self {
        Self::InvalidSignature(err.to_string())
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn input_sql_err(message: impl Into<String>) -> rusqlite::Error {
    rusqlite::Error::ToSqlConversionFailure(Box::new(std::io::Error::new(
        std::io::ErrorKind::InvalidInput,
        message.into(),
    )))
}

fn from_sql_err(col: usize, message: impl Into<String>) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(
        col,
        rusqlite::types::Type::Text,
        Box::new(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            message.into(),
        )),
    )
}

fn buoy_source_kind_as_str(kind: BuoySourceKind) -> &'static str {
    match kind {
        BuoySourceKind::NoaaNdbc => "noaa_ndbc",
        BuoySourceKind::NoaaBuoyCam => "noaa_buoy_cam",
        BuoySourceKind::NoaaCoOps => "noaa_co_ops",
        BuoySourceKind::OpenMeteo => "open_meteo",
        BuoySourceKind::UsgsSeismic => "usgs_seismic",
    }
}

fn parse_buoy_source_kind(raw: &str, col: usize) -> rusqlite::Result<BuoySourceKind> {
    match raw {
        "noaa_ndbc" => Ok(BuoySourceKind::NoaaNdbc),
        "noaa_buoy_cam" => Ok(BuoySourceKind::NoaaBuoyCam),
        "noaa_co_ops" => Ok(BuoySourceKind::NoaaCoOps),
        "open_meteo" => Ok(BuoySourceKind::OpenMeteo),
        "usgs_seismic" => Ok(BuoySourceKind::UsgsSeismic),
        other => Err(from_sql_err(
            col,
            format!("unknown buoy source_kind: {other}"),
        )),
    }
}

fn water_type_as_str(wt: WaterType) -> &'static str {
    match wt {
        WaterType::Saltwater => "saltwater",
        WaterType::Freshwater => "freshwater",
        WaterType::Estuary => "estuary",
    }
}

fn parse_water_type(raw: &str, col: usize) -> rusqlite::Result<WaterType> {
    match raw {
        "saltwater" => Ok(WaterType::Saltwater),
        "freshwater" => Ok(WaterType::Freshwater),
        "estuary" => Ok(WaterType::Estuary),
        other => Err(from_sql_err(col, format!("unknown water_type: {other}"))),
    }
}

fn water_body_kind_as_str(kind: WaterBodyKind) -> &'static str {
    match kind {
        WaterBodyKind::River => "river",
        WaterBodyKind::Lake => "lake",
    }
}

fn parse_water_body_kind(raw: &str, col: usize) -> rusqlite::Result<WaterBodyKind> {
    match raw {
        "river" => Ok(WaterBodyKind::River),
        "lake" => Ok(WaterBodyKind::Lake),
        other => Err(from_sql_err(
            col,
            format!("unknown water_body_kind: {other}"),
        )),
    }
}

fn parse_fragment_strict(raw: &str, col: usize) -> rusqlite::Result<TwoCharFragment> {
    let mut chars = raw.chars();
    match (chars.next(), chars.next(), chars.next()) {
        (Some(d), Some(a), None) => TwoCharFragment::new(d, a)
            .map_err(|_| from_sql_err(col, format!("invalid fragment: {raw}"))),
        _ => Err(from_sql_err(col, format!("invalid fragment: {raw}"))),
    }
}

fn validate_and_quantize_coord(
    val: Option<f64>,
    min: f64,
    max: f64,
    field: &str,
) -> Result<Option<f64>, CatalogError> {
    match val {
        Some(v) => {
            if !v.is_finite() || !(min..=max).contains(&v) {
                return Err(CatalogError::InvalidInput(format!(
                    "invalid basin {field}: {v}"
                )));
            }
            Ok(Some(crate::mmdb::quantize_coarse_deg(v)))
        }
        None => Ok(None),
    }
}

/// Validates basin metadata and quantizes optional coordinates to ~0.1 deg (~11.1 km).
pub(crate) fn validate_and_quantize_basin_spec(
    spec: &StreamBasinSpec,
) -> Result<StreamBasinSpec, CatalogError> {
    let basin_id = spec.basin_id.trim();
    if basin_id.is_empty() {
        return Err(CatalogError::InvalidInput(
            "basin_id must not be empty".to_string(),
        ));
    }
    let display_name = spec.display_name.trim();
    if display_name.is_empty() {
        return Err(CatalogError::InvalidInput(
            "display_name must not be empty".to_string(),
        ));
    }
    if !spec.expected_hz.is_finite() || spec.expected_hz <= 0.0 {
        return Err(CatalogError::InvalidInput(format!(
            "expected_hz must be finite and positive, got {}",
            spec.expected_hz
        )));
    }
    let approx_lat = validate_and_quantize_coord(spec.approx_lat, -90.0, 90.0, "approx_lat")?;
    let approx_lon = validate_and_quantize_coord(spec.approx_lon, -180.0, 180.0, "approx_lon")?;
    let approx_country = spec
        .approx_country
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    Ok(StreamBasinSpec {
        basin_id: basin_id.to_string(),
        display_name: display_name.to_string(),
        kind: spec.kind,
        expected_hz: spec.expected_hz,
        approx_lat,
        approx_lon,
        approx_country,
    })
}

fn seed_ecosystems() -> [EcosystemTaxonomy; 3] {
    [
        EcosystemTaxonomy {
            ecosystem_id: "agua_salada".to_string(),
            name: "Agua Salada".to_string(),
            water_type: WaterType::Saltwater,
            description: "Open oceanic corridors, coastal reefs, and pelagic currents.".to_string(),
        },
        EcosystemTaxonomy {
            ecosystem_id: "agua_dulce".to_string(),
            name: "Agua Dulce".to_string(),
            water_type: WaterType::Freshwater,
            description: "Inland MCP rivers, lakes, and freshwater telemetry basins.".to_string(),
        },
        EcosystemTaxonomy {
            ecosystem_id: "estuario".to_string(),
            name: "Estuario".to_string(),
            water_type: WaterType::Estuary,
            description: "Brackish coastal mixing zones linking rivers, ports, and oceans."
                .to_string(),
        },
    ]
}

fn seed_fish_species() -> [FishSpeciesSpec; 4] {
    [
        FishSpeciesSpec {
            species_id: "anonymous_digital".to_string(),
            display_name: "Anonymous Digital".to_string(),
            color_hex: "#64748B".to_string(),
            is_master_tier: false,
            requires_kyc: false,
            base_speed: 1.0,
        },
        FishSpeciesSpec {
            species_id: "facecheck_standard".to_string(),
            display_name: "FaceCheck Standard".to_string(),
            color_hex: "#38BDF8".to_string(),
            is_master_tier: false,
            requires_kyc: false,
            base_speed: 1.25,
        },
        FishSpeciesSpec {
            species_id: "facecheck_kyc_verified".to_string(),
            display_name: "FaceCheck KYC Verified".to_string(),
            color_hex: "#10B981".to_string(),
            is_master_tier: false,
            requires_kyc: true,
            base_speed: 1.5,
        },
        FishSpeciesSpec {
            species_id: "facecheck_master".to_string(),
            display_name: "FaceCheck Master".to_string(),
            color_hex: "#F59E0B".to_string(),
            is_master_tier: true,
            requires_kyc: true,
            base_speed: 1.85,
        },
    ]
}

fn seed_fish_schools() -> [FishSchoolSpec; 6] {
    [
        FishSchoolSpec {
            school_id: "school-north-pacific".to_string(),
            region_name: "North Pacific Corridor".to_string(),
            water_type: WaterType::Saltwater,
            center_lat: 35.0,
            center_lon: -155.0,
            radius_km: 3500.0,
        },
        FishSchoolSpec {
            school_id: "school-north-atlantic".to_string(),
            region_name: "North Atlantic Gulf Stream".to_string(),
            water_type: WaterType::Saltwater,
            center_lat: 38.0,
            center_lon: -42.0,
            radius_km: 3000.0,
        },
        FishSchoolSpec {
            school_id: "school-caribbean-gulf".to_string(),
            region_name: "Gulf & Caribbean Basin".to_string(),
            water_type: WaterType::Saltwater,
            center_lat: 22.5,
            center_lon: -84.0,
            radius_km: 1800.0,
        },
        FishSchoolSpec {
            school_id: "school-south-pacific".to_string(),
            region_name: "South Pacific Gyre".to_string(),
            water_type: WaterType::Saltwater,
            center_lat: -24.0,
            center_lon: -125.0,
            radius_km: 3500.0,
        },
        FishSchoolSpec {
            school_id: "school-indian-ocean".to_string(),
            region_name: "Indian Ocean Monsoon Belt".to_string(),
            water_type: WaterType::Saltwater,
            center_lat: -10.0,
            center_lon: 75.0,
            radius_km: 3200.0,
        },
        FishSchoolSpec {
            school_id: "school-baltic-nordic".to_string(),
            region_name: "Baltic & Nordic Estuary".to_string(),
            water_type: WaterType::Estuary,
            center_lat: 58.5,
            center_lon: 19.5,
            radius_km: 900.0,
        },
    ]
}

fn seed_default_basin() -> StreamBasinSpec {
    StreamBasinSpec {
        basin_id: "river:public-global".to_string(),
        display_name: "Public Global Digital River".to_string(),
        kind: WaterBodyKind::River,
        expected_hz: 1.0,
        approx_lat: None,
        approx_lon: None,
        approx_country: None,
    }
}

/// Persistent SQLite store for DigitalTerraKey's `< 5 MB` structural catalog (`DTK_CATALOG:v1.0.0`).
pub struct DtkCatalogStore {
    conn: Connection,
}

impl DtkCatalogStore {
    /// Opens (or creates) the catalog SQLite database (including `":memory:"`), verifies SHA-256
    /// migrations inside explicit transactions, seeds structural taxonomy idempotently, and
    /// enforces immutable `world_genesis` key and `world_id` consistency.
    pub fn open_and_migrate(
        path: &str,
        world_id: &str,
        genesis_unix_sec: i64,
        signer: &BeaconSigner,
    ) -> Result<Self, CatalogError> {
        if world_id.trim().is_empty() {
            return Err(CatalogError::Sqlite(input_sql_err(
                "world_id must not be empty",
            )));
        }

        let mut conn = if path == ":memory:" {
            Connection::open_in_memory()?
        } else {
            if let Some(parent) = std::path::Path::new(path).parent() {
                if !parent.as_os_str().is_empty() {
                    let _ = std::fs::create_dir_all(parent);
                }
            }
            Connection::open(path)?
        };

        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA foreign_keys = ON;
             PRAGMA busy_timeout = 5000;",
        )?;

        Self::apply_migrations(&mut conn)?;

        let tx = conn.transaction()?;
        Self::seed_defaults_tx(&tx)?;
        Self::enforce_or_init_genesis_tx(&tx, world_id, genesis_unix_sec, signer)?;
        tx.commit()?;

        Ok(Self { conn })
    }

    fn apply_migrations(conn: &mut Connection) -> Result<(), CatalogError> {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS dtk_catalog_migrations (
                version INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                sha256 TEXT NOT NULL,
                applied_at_ms INTEGER NOT NULL
            );",
        )?;

        let max_supported = MIGRATIONS.iter().map(|&(v, _, _)| v).max().unwrap_or(0);
        let max_applied: i64 = conn.query_row(
            "SELECT COALESCE(MAX(version), 0) FROM dtk_catalog_migrations",
            [],
            |r| r.get(0),
        )?;
        if max_applied > max_supported {
            return Err(CatalogError::UnsupportedSchemaVersion {
                found: max_applied,
                max_supported,
            });
        }

        for &(version, name, sql) in MIGRATIONS {
            let expected_sha256 = sha256_hex(sql);
            let tx = conn.transaction()?;
            let existing: Option<(String, String)> = tx
                .query_row(
                    "SELECT name, sha256 FROM dtk_catalog_migrations WHERE version = ?1",
                    params![version],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;

            match existing {
                Some((stored_name, stored_sha256)) => {
                    if stored_sha256 != expected_sha256 || stored_name != name {
                        return Err(CatalogError::MigrationChecksumMismatch {
                            version,
                            name: stored_name,
                            expected_sha256,
                            actual_sha256: stored_sha256,
                        });
                    }
                    tx.commit()?;
                }
                None => {
                    tx.execute_batch(sql)?;
                    tx.execute(
                        "INSERT INTO dtk_catalog_migrations (version, name, sha256, applied_at_ms)
                         VALUES (?1, ?2, ?3, ?4)",
                        params![version, name, expected_sha256, now_ms()],
                    )?;
                    tx.commit()?;
                }
            }
        }
        Ok(())
    }

    fn seed_defaults_tx(tx: &Transaction<'_>) -> Result<(), CatalogError> {
        let ts_ms = now_ms();

        for b in seed_default_buoys() {
            tx.execute(
                "INSERT OR IGNORE INTO catalog_buoys (buoy_id, name, source_kind, lat, lon, updated_at_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    b.buoy_id,
                    b.name,
                    buoy_source_kind_as_str(b.source_kind),
                    b.lat,
                    b.lon,
                    ts_ms
                ],
            )?;
        }

        for lh in seed_default_lighthouses() {
            tx.execute(
                "INSERT OR IGNORE INTO catalog_lighthouses (
                     lighthouse_id, name, port_unlocode, country_code, customs_authority,
                     lat, lon, range_km, last_fragment, updated_at_ms
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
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
        }

        for eco in seed_ecosystems() {
            tx.execute(
                "INSERT OR IGNORE INTO taxonomy_ecosystems (ecosystem_id, name, water_type, description)
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    eco.ecosystem_id,
                    eco.name,
                    water_type_as_str(eco.water_type),
                    eco.description
                ],
            )?;
        }

        for species in seed_fish_species() {
            tx.execute(
                "INSERT OR IGNORE INTO taxonomy_fish_species (
                     species_id, display_name, color_hex, is_master_tier, requires_kyc, base_speed
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    species.species_id,
                    species.display_name,
                    species.color_hex,
                    i64::from(species.is_master_tier),
                    i64::from(species.requires_kyc),
                    species.base_speed
                ],
            )?;
        }

        for school in seed_fish_schools() {
            tx.execute(
                "INSERT OR IGNORE INTO taxonomy_schools (
                     school_id, region_name, water_type, center_lat, center_lon, radius_km
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    school.school_id,
                    school.region_name,
                    water_type_as_str(school.water_type),
                    school.center_lat,
                    school.center_lon,
                    school.radius_km
                ],
            )?;
        }

        let basin = seed_default_basin();
        tx.execute(
            "INSERT OR IGNORE INTO catalog_basins (
                 basin_id, display_name, kind, expected_hz, approx_lat, approx_lon, approx_country, created_at_ms
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                basin.basin_id,
                basin.display_name,
                water_body_kind_as_str(basin.kind),
                basin.expected_hz,
                basin.approx_lat,
                basin.approx_lon,
                basin.approx_country,
                ts_ms
            ],
        )?;

        for (sensor_id, label, _url, lat, lon) in seed_default_ping_targets() {
            tx.execute(
                "INSERT OR IGNORE INTO catalog_sensors (sensor_id, sensor_kind, label, lat, lon)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![sensor_id, "ping_current", label, lat, lon],
            )?;
        }

        Ok(())
    }

    fn enforce_or_init_genesis_tx(
        tx: &Transaction<'_>,
        world_id: &str,
        genesis_unix_sec: i64,
        signer: &BeaconSigner,
    ) -> Result<(), CatalogError> {
        let expected_pubkey_hex = signer.public_key_hex();
        let existing: Option<WorldGenesis> = tx
            .query_row(
                "SELECT world_id, architect_version, catalog_version, spec_sha256, genesis_unix_sec, beacon_pubkey_hex
                 FROM world_genesis WHERE id = 1",
                [],
                |r| {
                    Ok(WorldGenesis {
                        world_id: r.get(0)?,
                        architect_version: r.get(1)?,
                        catalog_version: r.get(2)?,
                        spec_sha256: r.get(3)?,
                        genesis_unix_sec: r.get(4)?,
                        beacon_pubkey_hex: r.get(5)?,
                    })
                },
            )
            .optional()?;

        match existing {
            Some(stored) => {
                if stored.beacon_pubkey_hex != expected_pubkey_hex || stored.world_id != world_id {
                    return Err(CatalogError::BeaconKeyMismatch {
                        expected_world_id: world_id.to_string(),
                        stored_world_id: stored.world_id,
                        expected_pubkey_hex,
                        stored_pubkey_hex: stored.beacon_pubkey_hex,
                    });
                }
            }
            None => {
                tx.execute(
                    "INSERT INTO world_genesis (
                         id, world_id, architect_version, catalog_version, spec_sha256,
                         genesis_unix_sec, beacon_pubkey_hex, created_at_ms
                     ) VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                    params![
                        world_id,
                        ARCHITECT_VERSION,
                        DTK_CATALOG_VERSION,
                        architect_v1_spec_sha256_hex(),
                        genesis_unix_sec,
                        expected_pubkey_hex,
                        now_ms()
                    ],
                )?;
            }
        }
        Ok(())
    }

    /// Returns the immutable [`WorldGenesis`] metadata persisted in the catalog.
    pub fn genesis(&self) -> Result<WorldGenesis, CatalogError> {
        Ok(self.conn.query_row(
            "SELECT world_id, architect_version, catalog_version, spec_sha256, genesis_unix_sec, beacon_pubkey_hex
             FROM world_genesis WHERE id = 1",
            [],
            |r| {
                Ok(WorldGenesis {
                    world_id: r.get(0)?,
                    architect_version: r.get(1)?,
                    catalog_version: r.get(2)?,
                    spec_sha256: r.get(3)?,
                    genesis_unix_sec: r.get(4)?,
                    beacon_pubkey_hex: r.get(5)?,
                })
            },
        )?)
    }

    /// Returns the highest applied structural catalog migration version.
    pub fn schema_migration_version(&self) -> Result<u32, CatalogError> {
        let ver: i64 = self.conn.query_row(
            "SELECT COALESCE(MAX(version), 0) FROM dtk_catalog_migrations",
            [],
            |r| r.get(0),
        )?;
        Ok(u32::try_from(ver).unwrap_or(0))
    }

    /// Inserts or updates a structural buoy station origin in `catalog_buoys`.
    pub fn upsert_buoy_origin(&self, b: &BuoyOrigin) -> Result<(), CatalogError> {
        if b.buoy_id.trim().is_empty() {
            return Err(CatalogError::Sqlite(input_sql_err(
                "buoy_id must not be empty",
            )));
        }
        if !b.lat.is_finite() || !(-90.0..=90.0).contains(&b.lat) {
            return Err(CatalogError::Sqlite(input_sql_err(format!(
                "invalid buoy latitude: {}",
                b.lat
            ))));
        }
        if !b.lon.is_finite() || !(-180.0..=180.0).contains(&b.lon) {
            return Err(CatalogError::Sqlite(input_sql_err(format!(
                "invalid buoy longitude: {}",
                b.lon
            ))));
        }

        self.conn.execute(
            "INSERT INTO catalog_buoys (buoy_id, name, source_kind, lat, lon, updated_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(buoy_id) DO UPDATE SET
               name = excluded.name,
               source_kind = excluded.source_kind,
               lat = excluded.lat,
               lon = excluded.lon,
               updated_at_ms = excluded.updated_at_ms",
            params![
                b.buoy_id,
                b.name,
                buoy_source_kind_as_str(b.source_kind),
                b.lat,
                b.lon,
                now_ms()
            ],
        )?;
        Ok(())
    }

    /// Lists all registered buoys ordered deterministically by `buoy_id`.
    pub fn list_buoy_origins(&self) -> Result<Vec<BuoyOrigin>, CatalogError> {
        let mut stmt = self.conn.prepare(
            "SELECT buoy_id, name, source_kind, lat, lon
             FROM catalog_buoys
             ORDER BY buoy_id ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            let kind_s: String = r.get(2)?;
            Ok(BuoyOrigin {
                buoy_id: r.get(0)?,
                name: r.get(1)?,
                source_kind: parse_buoy_source_kind(&kind_s, 2)?,
                lat: r.get(3)?,
                lon: r.get(4)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Lists all structural UN/LOCODE lighthouses ordered deterministically by `lighthouse_id`.
    pub fn list_lighthouses(&self) -> Result<Vec<Lighthouse>, CatalogError> {
        let mut stmt = self.conn.prepare(
            "SELECT lighthouse_id, name, port_unlocode, country_code, customs_authority,
                    lat, lon, range_km, last_fragment, updated_at_ms
             FROM catalog_lighthouses
             ORDER BY lighthouse_id ASC",
        )?;
        let rows = stmt.query_map([], |r| {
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
                last_fragment: parse_fragment_strict(&frag_s, 8)?,
                updated_at_ms: r.get(9)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Lists all fish species taxonomy rows ordered deterministically by `species_id`.
    pub fn list_fish_species(&self) -> Result<Vec<FishSpeciesSpec>, CatalogError> {
        let mut stmt = self.conn.prepare(
            "SELECT species_id, display_name, color_hex, is_master_tier, requires_kyc, base_speed
             FROM taxonomy_fish_species
             ORDER BY species_id ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(FishSpeciesSpec {
                species_id: r.get(0)?,
                display_name: r.get(1)?,
                color_hex: r.get(2)?,
                is_master_tier: r.get::<_, i64>(3)? != 0,
                requires_kyc: r.get::<_, i64>(4)? != 0,
                base_speed: r.get(5)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Lists all ocean fish school regions ordered deterministically by `school_id`.
    pub fn list_fish_schools(&self) -> Result<Vec<FishSchoolSpec>, CatalogError> {
        let mut stmt = self.conn.prepare(
            "SELECT school_id, region_name, water_type, center_lat, center_lon, radius_km
             FROM taxonomy_schools
             ORDER BY school_id ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            let wt_s: String = r.get(2)?;
            Ok(FishSchoolSpec {
                school_id: r.get(0)?,
                region_name: r.get(1)?,
                water_type: parse_water_type(&wt_s, 2)?,
                center_lat: r.get(3)?,
                center_lon: r.get(4)?,
                radius_km: r.get(5)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Lists all water ecosystem taxonomy entries ordered deterministically by `ecosystem_id`.
    pub fn list_ecosystems(&self) -> Result<Vec<EcosystemTaxonomy>, CatalogError> {
        let mut stmt = self.conn.prepare(
            "SELECT ecosystem_id, name, water_type, description
             FROM taxonomy_ecosystems
             ORDER BY ecosystem_id ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            let wt_s: String = r.get(2)?;
            Ok(EcosystemTaxonomy {
                ecosystem_id: r.get(0)?,
                name: r.get(1)?,
                water_type: parse_water_type(&wt_s, 2)?,
                description: r.get(3)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Lists all registered MCP stream basins ordered deterministically by `basin_id`.
    pub fn list_basins(&self) -> Result<Vec<StreamBasinSpec>, CatalogError> {
        let mut stmt = self.conn.prepare(
            "SELECT basin_id, display_name, kind, expected_hz, approx_lat, approx_lon, approx_country
             FROM catalog_basins
             ORDER BY basin_id ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            let kind_s: String = r.get(2)?;
            Ok(StreamBasinSpec {
                basin_id: r.get(0)?,
                display_name: r.get(1)?,
                kind: parse_water_body_kind(&kind_s, 2)?,
                expected_hz: r.get(3)?,
                approx_lat: r.get(4)?,
                approx_lon: r.get(5)?,
                approx_country: r.get(6)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Inserts or updates a structural MCP river/lake basin in `catalog_basins`.
    pub fn upsert_basin(&self, spec: &StreamBasinSpec) -> Result<(), CatalogError> {
        Self::upsert_basin_on_conn(&self.conn, spec).map(|_| ())
    }

    /// Persists a hashed access-control token metadata row in `catalog_access_control`.
    pub fn insert_access_control_key(
        &self,
        key_id: &str,
        client_name: &str,
        token_sha256: &str,
        scopes: &[String],
    ) -> Result<(), CatalogError> {
        Self::insert_access_control_key_on_conn(
            &self.conn,
            key_id,
            client_name,
            token_sha256,
            scopes,
        )
    }

    /// Atomically upserts a validated, quantized basin and inserts its hashed
    /// access-control key inside a single SQLite transaction.
    pub fn register_basin_and_key_tx(
        &mut self,
        spec: &StreamBasinSpec,
        key_id: &str,
        client_name: &str,
        token_sha256: &str,
        scopes: &[String],
    ) -> Result<StreamBasinSpec, CatalogError> {
        let normalized = validate_and_quantize_basin_spec(spec)?;
        let tx = self.conn.transaction()?;
        Self::upsert_basin_on_conn(&tx, &normalized)?;
        Self::insert_access_control_key_on_conn(&tx, key_id, client_name, token_sha256, scopes)?;
        tx.commit()?;
        Ok(normalized)
    }

    fn upsert_basin_on_conn(
        conn: &Connection,
        spec: &StreamBasinSpec,
    ) -> Result<StreamBasinSpec, CatalogError> {
        let normalized = validate_and_quantize_basin_spec(spec)?;
        conn.execute(
            "INSERT INTO catalog_basins (
                 basin_id, display_name, kind, expected_hz, approx_lat, approx_lon, approx_country, created_at_ms
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(basin_id) DO UPDATE SET
               display_name = excluded.display_name,
               kind = excluded.kind,
               expected_hz = excluded.expected_hz,
               approx_lat = excluded.approx_lat,
               approx_lon = excluded.approx_lon,
               approx_country = excluded.approx_country",
            params![
                normalized.basin_id,
                normalized.display_name,
                water_body_kind_as_str(normalized.kind),
                normalized.expected_hz,
                normalized.approx_lat,
                normalized.approx_lon,
                normalized.approx_country,
                now_ms()
            ],
        )?;
        Ok(normalized)
    }

    fn insert_access_control_key_on_conn(
        conn: &Connection,
        key_id: &str,
        client_name: &str,
        token_sha256: &str,
        scopes: &[String],
    ) -> Result<(), CatalogError> {
        let key_id = key_id.trim();
        if key_id.is_empty() {
            return Err(CatalogError::InvalidInput(
                "key_id must not be empty".to_string(),
            ));
        }
        let client_name = client_name.trim();
        if client_name.is_empty() {
            return Err(CatalogError::InvalidInput(
                "client_name must not be empty".to_string(),
            ));
        }
        let token_hash = token_sha256.trim();
        if token_hash.len() != 64 || !token_hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(CatalogError::InvalidInput(
                "token_sha256 must be a 64-character hex digest".to_string(),
            ));
        }
        let scopes_json = serde_json::to_string(scopes)
            .map_err(|e| CatalogError::InvalidInput(format!("invalid scopes JSON: {e}")))?;

        conn.execute(
            "INSERT INTO catalog_access_control (
                 key_id, client_name, key_sha256, scopes_json, enabled, revoked_at_ms, created_at_ms
             ) VALUES (?1, ?2, ?3, ?4, 1, NULL, ?5)",
            params![
                key_id,
                client_name,
                token_hash.to_ascii_lowercase(),
                scopes_json,
                now_ms()
            ],
        )?;
        Ok(())
    }

    /// Marks an access-control `key_id` as revoked in `catalog_access_control`.
    /// Returns `Ok(true)` if the key existed and was marked revoked, or `Ok(false)` if not found.
    pub fn revoke_access_key(&self, key_id: &str) -> Result<bool, CatalogError> {
        let key_id = key_id.trim();
        if key_id.is_empty() {
            return Err(CatalogError::InvalidInput(
                "key_id must not be empty".to_string(),
            ));
        }
        let changed = self.conn.execute(
            "UPDATE catalog_access_control
             SET enabled = 0,
                 revoked_at_ms = COALESCE(revoked_at_ms, ?2)
             WHERE key_id = ?1",
            params![key_id, now_ms()],
        )?;
        Ok(changed > 0)
    }

    /// Returns the set of all disabled or revoked `key_id` values for in-RAM rejection.
    pub fn list_revoked_key_ids(&self) -> Result<HashSet<String>, CatalogError> {
        let mut stmt = self.conn.prepare(
            "SELECT key_id
             FROM catalog_access_control
             WHERE enabled = 0 OR revoked_at_ms IS NOT NULL
             ORDER BY key_id ASC",
        )?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        Ok(rows.collect::<rusqlite::Result<HashSet<_>>>()?)
    }

    /// Lists all structural sensor probes ordered deterministically by `sensor_id`.
    pub fn list_sensors(&self) -> Result<Vec<SensorCatalogEntry>, CatalogError> {
        let mut stmt = self.conn.prepare(
            "SELECT sensor_id, sensor_kind, label, lat, lon
             FROM catalog_sensors
             ORDER BY sensor_id ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(SensorCatalogEntry {
                sensor_id: r.get(0)?,
                sensor_kind: r.get(1)?,
                label: r.get(2)?,
                lat: r.get(3)?,
                lon: r.get(4)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Exports a deterministic, BLAKE3-addressed, Ed25519-signed [`SignedCatalogManifest`].
    /// Fails closed with [`CatalogError::BeaconKeyMismatch`] if `signer` does not match `world_genesis`.
    pub fn export_signed_manifest(
        &self,
        signer: &BeaconSigner,
    ) -> Result<SignedCatalogManifest, CatalogError> {
        let genesis = self.genesis()?;
        let signer_pubkey = signer.public_key_hex();
        if genesis.beacon_pubkey_hex != signer_pubkey {
            return Err(CatalogError::BeaconKeyMismatch {
                expected_world_id: genesis.world_id.clone(),
                stored_world_id: genesis.world_id,
                expected_pubkey_hex: signer_pubkey,
                stored_pubkey_hex: genesis.beacon_pubkey_hex,
            });
        }

        let payload = CatalogPayload {
            catalog_version: DTK_CATALOG_VERSION.to_string(),
            schema_migration_version: self.schema_migration_version()?,
            genesis,
            buoys: self.list_buoy_origins()?,
            lighthouses: self.list_lighthouses()?,
            fish_species: self.list_fish_species()?,
            fish_schools: self.list_fish_schools()?,
            ecosystems: self.list_ecosystems()?,
            basins: self.list_basins()?,
            sensors: self.list_sensors()?,
        };

        let payload_bytes = serde_json::to_vec(&payload)
            .map_err(|e| CatalogError::InvalidSignature(format!("canonical json error: {e}")))?;
        let (catalog_cid_blake3, signature_hex) = signer.sign_catalog_bytes(&payload_bytes);

        Ok(SignedCatalogManifest {
            catalog_cid_blake3,
            signature_hex,
            payload,
        })
    }
}

/// Verifies a [`SignedCatalogManifest`] against `expected_pubkey_hex` using domain-separated
/// `BLAKE3` (`DIGITALTERRAKEY:ARCH:v1:CATALOG_MANIFEST`) and strict Ed25519 verification.
pub fn verify_signed_catalog(
    manifest: &SignedCatalogManifest,
    expected_pubkey_hex: &str,
) -> Result<(), CatalogError> {
    let payload_bytes = serde_json::to_vec(&manifest.payload)
        .map_err(|e| CatalogError::InvalidSignature(format!("canonical json error: {e}")))?;
    verify_catalog_bytes(
        &payload_bytes,
        &manifest.catalog_cid_blake3,
        &manifest.signature_hex,
        expected_pubkey_hex,
    )?;
    if manifest.payload.genesis.beacon_pubkey_hex != expected_pubkey_hex {
        return Err(CatalogError::BeaconKeyMismatch {
            expected_world_id: manifest.payload.genesis.world_id.clone(),
            stored_world_id: manifest.payload.genesis.world_id.clone(),
            expected_pubkey_hex: expected_pubkey_hex.to_string(),
            stored_pubkey_hex: manifest.payload.genesis.beacon_pubkey_hex.clone(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use digitalterrakey_crypto::BeaconSigner;
    use digitalterrakey_domain::{
        BuoyOrigin, BuoySourceKind, DEFAULT_WORLD_ID, DTK_CATALOG_VERSION,
    };

    #[test]
    fn catalog_migrates_verifies_signed_manifest_and_enforces_genesis_key() {
        let dir = std::env::temp_dir().join(format!("dtk-cat-{}.db", uuid::Uuid::new_v4()));
        let path = dir.to_string_lossy().to_string();
        let signer_a = BeaconSigner::from_seed([11u8; 32]);
        let signer_b = BeaconSigner::from_seed([22u8; 32]);

        let store =
            DtkCatalogStore::open_and_migrate(&path, DEFAULT_WORLD_ID, 1_796_600_000, &signer_a)
                .expect("open and migrate v1 catalog");
        let manifest = store
            .export_signed_manifest(&signer_a)
            .expect("export signed manifest");
        assert_eq!(manifest.payload.catalog_version, DTK_CATALOG_VERSION);
        assert_eq!(manifest.payload.schema_migration_version, 1);
        assert_eq!(manifest.payload.genesis.world_id, DEFAULT_WORLD_ID);
        assert_eq!(manifest.payload.genesis.genesis_unix_sec, 1_796_600_000);
        assert_eq!(
            manifest.payload.genesis.beacon_pubkey_hex,
            signer_a.public_key_hex()
        );
        assert_eq!(manifest.payload.buoys.len(), 8);
        assert_eq!(manifest.payload.lighthouses.len(), 6);
        assert_eq!(manifest.payload.fish_species.len(), 4);
        assert_eq!(manifest.payload.fish_schools.len(), 6);
        assert_eq!(manifest.payload.ecosystems.len(), 3);
        assert_eq!(manifest.payload.basins.len(), 1);
        assert_eq!(manifest.payload.basins[0].basin_id, "river:public-global");
        assert_eq!(manifest.payload.sensors.len(), 4);
        assert!(verify_signed_catalog(&manifest, &signer_a.public_key_hex()).is_ok());

        // Wire JSON roundtrip must verify identically
        let wire_json = serde_json::to_string(&manifest).unwrap();
        let decoded: SignedCatalogManifest = serde_json::from_str(&wire_json).unwrap();
        assert!(verify_signed_catalog(&decoded, &signer_a.public_key_hex()).is_ok());

        // Tampering any field must fail Ed25519/BLAKE3 verification
        let mut tampered = manifest.clone();
        tampered.payload.genesis.world_id = "DTK-W99".into();
        assert!(verify_signed_catalog(&tampered, &signer_a.public_key_hex()).is_err());

        drop(store);

        // Reopening with a DIFFERENT beacon seed MUST fail closed (ERR_BEACON_KEY_MISMATCH)
        let err =
            DtkCatalogStore::open_and_migrate(&path, DEFAULT_WORLD_ID, 1_796_600_000, &signer_b);
        assert!(matches!(err, Err(CatalogError::BeaconKeyMismatch { .. })));

        // Reopening with a DIFFERENT world_id MUST also fail closed
        let err_world =
            DtkCatalogStore::open_and_migrate(&path, "DTK-W99", 1_796_600_000, &signer_a);
        assert!(matches!(
            err_world,
            Err(CatalogError::BeaconKeyMismatch { .. })
        ));

        // Reopening with original seed MUST succeed idempotently (and preserve original genesis_unix_sec)
        let reopened =
            DtkCatalogStore::open_and_migrate(&path, DEFAULT_WORLD_ID, 1_796_699_999, &signer_a)
                .expect("reopen with original seed succeeds");
        assert_eq!(reopened.genesis().unwrap().genesis_unix_sec, 1_796_600_000);
        let meta = std::fs::metadata(&dir).expect("catalog db file metadata");
        assert!(
            meta.len() < 5 * 1024 * 1024,
            "structural catalog must stay < 5 MB"
        );
        drop(reopened);

        let _ = std::fs::remove_file(&dir);
        let _ = std::fs::remove_file(format!("{path}-wal"));
        let _ = std::fs::remove_file(format!("{path}-shm"));
    }

    #[test]
    fn catalog_supports_in_memory_mode_and_upsert_buoy_origin() {
        let signer = BeaconSigner::from_seed([33u8; 32]);
        let store =
            DtkCatalogStore::open_and_migrate(":memory:", "DTK-W01", 1_796_600_000, &signer)
                .expect("in-memory catalog opens");

        let g = store.genesis().expect("genesis present");
        assert_eq!(g.world_id, "DTK-W01");
        assert_eq!(g.beacon_pubkey_hex, signer.public_key_hex());

        // Invalid buoy inputs are rejected
        assert!(store
            .upsert_buoy_origin(&BuoyOrigin {
                buoy_id: "   ".into(),
                name: "Bad".into(),
                source_kind: BuoySourceKind::NoaaNdbc,
                lat: 0.0,
                lon: 0.0,
            })
            .is_err());
        assert!(store
            .upsert_buoy_origin(&BuoyOrigin {
                buoy_id: "NDBC-BAD".into(),
                name: "Bad Lat".into(),
                source_kind: BuoySourceKind::NoaaNdbc,
                lat: 91.0,
                lon: 0.0,
            })
            .is_err());

        let new_buoy = BuoyOrigin {
            buoy_id: "NDBC-46059".into(),
            name: "California Offshore".into(),
            source_kind: BuoySourceKind::NoaaNdbc,
            lat: 38.05,
            lon: -129.97,
        };
        store
            .upsert_buoy_origin(&new_buoy)
            .expect("insert new buoy");
        let updated_buoy = BuoyOrigin {
            name: "California Offshore Updated".into(),
            ..new_buoy
        };
        store
            .upsert_buoy_origin(&updated_buoy)
            .expect("update existing buoy");

        let manifest = store
            .export_signed_manifest(&signer)
            .expect("manifest exports");
        assert_eq!(manifest.payload.buoys.len(), 9);
        let found = manifest
            .payload
            .buoys
            .iter()
            .find(|b| b.buoy_id == "NDBC-46059")
            .expect("upserted buoy present");
        assert_eq!(found.name, "California Offshore Updated");
        verify_signed_catalog(&manifest, &signer.public_key_hex()).unwrap();
    }

    #[test]
    fn catalog_enforces_migration_idempotency_and_rejects_checksum_mismatch() {
        let dir = std::env::temp_dir().join(format!("dtk-cat-mig-{}.db", uuid::Uuid::new_v4()));
        let path = dir.to_string_lossy().to_string();
        let signer = BeaconSigner::from_seed([44u8; 32]);

        let store = DtkCatalogStore::open_and_migrate(&path, "DTK-W01", 1_796_600_000, &signer)
            .expect("initial migration");
        drop(store);

        let conn = rusqlite::Connection::open(&path).expect("inspect raw sqlite");
        let (name, sha256, applied_at): (String, String, i64) = conn
            .query_row(
                "SELECT name, sha256, applied_at_ms FROM dtk_catalog_migrations WHERE version = 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .expect("migration 1 row exists");
        assert_eq!(name, "0001_structural_catalog_v1");
        assert_eq!(sha256.len(), 64);

        // Verify all structural tables exist
        for table in [
            "dtk_catalog_migrations",
            "world_genesis",
            "catalog_buoys",
            "catalog_lighthouses",
            "taxonomy_ecosystems",
            "taxonomy_fish_species",
            "taxonomy_schools",
            "catalog_basins",
            "catalog_sensors",
            "catalog_access_control",
        ] {
            let exists: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name=?1",
                    [table],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(exists, 1, "missing table {table}");
        }
        drop(conn);

        // Reopen idempotently and confirm applied_at_ms was untouched
        let reopened = DtkCatalogStore::open_and_migrate(&path, "DTK-W01", 1_796_600_000, &signer)
            .expect("idempotent reopen");
        drop(reopened);

        let conn = rusqlite::Connection::open(&path).expect("reopen raw sqlite");
        let applied_after: i64 = conn
            .query_row(
                "SELECT applied_at_ms FROM dtk_catalog_migrations WHERE version = 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(applied_after, applied_at);

        // Tamper migration SHA-256 and confirm fail-closed rejection
        conn.execute(
            "UPDATE dtk_catalog_migrations SET sha256 = ?1 WHERE version = 1",
            ["deadbeef".repeat(8)],
        )
        .unwrap();
        drop(conn);

        let err = DtkCatalogStore::open_and_migrate(&path, "DTK-W01", 1_796_600_000, &signer);
        assert!(matches!(
            err,
            Err(CatalogError::MigrationChecksumMismatch { version: 1, .. })
        ));

        let _ = std::fs::remove_file(&dir);
        let _ = std::fs::remove_file(format!("{path}-wal"));
        let _ = std::fs::remove_file(format!("{path}-shm"));
    }

    #[test]
    fn catalog_seeds_expected_taxonomy_and_rejects_tampered_manifest_or_wrong_signer() {
        let signer_a = BeaconSigner::from_seed([55u8; 32]);
        let signer_b = BeaconSigner::from_seed([66u8; 32]);
        let store =
            DtkCatalogStore::open_and_migrate(":memory:", "DTK-W01", 1_796_600_000, &signer_a)
                .expect("open in-memory catalog");

        let wrong_export = store.export_signed_manifest(&signer_b);
        assert!(matches!(
            wrong_export,
            Err(CatalogError::BeaconKeyMismatch { .. })
        ));

        let manifest = store.export_signed_manifest(&signer_a).unwrap();

        let species_ids: Vec<&str> = manifest
            .payload
            .fish_species
            .iter()
            .map(|s| s.species_id.as_str())
            .collect();
        for expected in [
            "anonymous_digital",
            "facecheck_standard",
            "facecheck_kyc_verified",
            "facecheck_master",
        ] {
            assert!(
                species_ids.contains(&expected),
                "missing species {expected}"
            );
        }

        let eco_ids: Vec<&str> = manifest
            .payload
            .ecosystems
            .iter()
            .map(|e| e.ecosystem_id.as_str())
            .collect();
        for expected in ["agua_salada", "agua_dulce", "estuario"] {
            assert!(eco_ids.contains(&expected), "missing ecosystem {expected}");
        }

        // Wrong expected public key must fail
        assert!(verify_signed_catalog(&manifest, &signer_b.public_key_hex()).is_err());

        // Tampered CID must fail
        let mut bad_cid = manifest.clone();
        bad_cid.catalog_cid_blake3 = "0".repeat(64);
        assert!(matches!(
            verify_signed_catalog(&bad_cid, &signer_a.public_key_hex()),
            Err(CatalogError::InvalidSignature(_))
        ));

        // Tampered fish species must fail
        let mut bad_species = manifest.clone();
        bad_species.payload.fish_species[0].base_speed += 1.0;
        assert!(matches!(
            verify_signed_catalog(&bad_species, &signer_a.public_key_hex()),
            Err(CatalogError::InvalidSignature(_))
        ));
    }

    #[test]
    fn catalog_rejects_unknown_higher_schema_version_fail_closed() {
        let dir = std::env::temp_dir().join(format!("dtk-cat-v99-{}.db", uuid::Uuid::new_v4()));
        let path = dir.to_string_lossy().to_string();
        let signer = BeaconSigner::from_seed([77u8; 32]);

        let store = DtkCatalogStore::open_and_migrate(&path, "DTK-W01", 1_796_600_000, &signer)
            .expect("initial v1 migration");
        drop(store);

        let conn = rusqlite::Connection::open(&path).expect("open raw sqlite");
        conn.execute(
            "INSERT INTO dtk_catalog_migrations (version, name, sha256, applied_at_ms)
             VALUES (?1, ?2, ?3, ?4)",
            params![99_i64, "0099_future_schema", "aa".repeat(32), 1_796_600_000_000_i64],
        )
        .unwrap();
        drop(conn);

        let res = DtkCatalogStore::open_and_migrate(&path, "DTK-W01", 1_796_600_000, &signer);
        assert!(
            matches!(
                res,
                Err(CatalogError::UnsupportedSchemaVersion {
                    found: 99,
                    max_supported: 1
                })
            ),
            "older binary must fail closed when DB has higher schema version 99"
        );

        let _ = std::fs::remove_file(&dir);
        let _ = std::fs::remove_file(format!("{path}-wal"));
        let _ = std::fs::remove_file(format!("{path}-shm"));

        // Also fail closed when a DB contains ONLY an unknown higher schema version row (no v1 row)
        let dir2 = std::env::temp_dir().join(format!("dtk-cat-only-v99-{}.db", uuid::Uuid::new_v4()));
        let path2 = dir2.to_string_lossy().to_string();
        let conn2 = rusqlite::Connection::open(&path2).unwrap();
        conn2
            .execute_batch(
                "CREATE TABLE dtk_catalog_migrations (
                    version INTEGER PRIMARY KEY,
                    name TEXT NOT NULL,
                    sha256 TEXT NOT NULL,
                    applied_at_ms INTEGER NOT NULL
                );
                INSERT INTO dtk_catalog_migrations (version, name, sha256, applied_at_ms)
                VALUES (99, '0099_future_schema', 'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb', 1796600000000);",
            )
            .unwrap();
        drop(conn2);

        let res2 = DtkCatalogStore::open_and_migrate(&path2, "DTK-W01", 1_796_600_000, &signer);
        assert!(matches!(
            res2,
            Err(CatalogError::UnsupportedSchemaVersion {
                found: 99,
                max_supported: 1
            })
        ));

        let _ = std::fs::remove_file(&dir2);
        let _ = std::fs::remove_file(format!("{path2}-wal"));
        let _ = std::fs::remove_file(format!("{path2}-shm"));
    }

    #[tokio::test]
    async fn catalog_persists_basins_and_access_control_revocations() {
        let dir = std::env::temp_dir().join(format!("dtk-cat-basin-{}.db", uuid::Uuid::new_v4()));
        let path = dir.to_string_lossy().to_string();
        let signer = BeaconSigner::from_seed([88u8; 32]);

        let store =
            DtkCatalogStore::open_and_migrate(&path, "DTK-W01", 1_796_600_000, &signer).unwrap();

        // Validation rejects blank basin_id, blank display_name, invalid expected_hz, or bad coords
        assert!(store
            .upsert_basin(&StreamBasinSpec {
                basin_id: "   ".into(),
                display_name: "Bad".into(),
                kind: WaterBodyKind::Lake,
                expected_hz: 1.0,
                approx_lat: None,
                approx_lon: None,
                approx_country: None,
            })
            .is_err());
        assert!(store
            .upsert_basin(&StreamBasinSpec {
                basin_id: "lake:bad-hz".into(),
                display_name: "Bad Hz".into(),
                kind: WaterBodyKind::Lake,
                expected_hz: 0.0,
                approx_lat: None,
                approx_lon: None,
                approx_country: None,
            })
            .is_err());
        assert!(store
            .upsert_basin(&StreamBasinSpec {
                basin_id: "lake:bad-lat".into(),
                display_name: "Bad Lat".into(),
                kind: WaterBodyKind::Lake,
                expected_hz: 1.0,
                approx_lat: Some(95.0),
                approx_lon: Some(0.0),
                approx_country: None,
            })
            .is_err());

        let chapala = StreamBasinSpec {
            basin_id: "lake:chapala".into(),
            display_name: "Lago de Chapala".into(),
            kind: WaterBodyKind::Lake,
            expected_hz: 2.5,
            approx_lat: Some(20.3),
            approx_lon: Some(-103.0),
            approx_country: Some("MX".into()),
        };
        store.upsert_basin(&chapala).unwrap();
        let chapala_updated = StreamBasinSpec {
            expected_hz: 5.0,
            ..chapala
        };
        store.upsert_basin(&chapala_updated).unwrap();

        let basins = store.list_basins().unwrap();
        assert_eq!(basins.len(), 2);
        let found = basins
            .iter()
            .find(|b| b.basin_id == "lake:chapala")
            .expect("upserted basin present");
        assert!((found.expected_hz - 5.0).abs() < 1e-9);
        assert_eq!(found.approx_country.as_deref(), Some("MX"));

        let raw_token = "dtk_stream_secret_sample_value";
        let token_sha = sha256_hex(raw_token);
        store
            .insert_access_control_key(
                "key-chapala-1",
                "HydroNode",
                &token_sha,
                &["mcp:push".into(), "stream:read".into()],
            )
            .unwrap();
        assert!(store.list_revoked_key_ids().unwrap().is_empty());

        assert!(store.revoke_access_key("key-chapala-1").unwrap());
        assert!(!store.revoke_access_key("nonexistent-key").unwrap());
        let revoked = store.list_revoked_key_ids().unwrap();
        assert!(revoked.contains("key-chapala-1"));
        drop(store);

        // AppState::new loads revoked_key_ids from catalog on startup
        let mut cfg = crate::state::AppConfig::in_memory_for_test();
        cfg.catalog_path = path.clone();
        cfg.beacon_seed = [88u8; 32];
        let state = crate::state::AppState::new(cfg).unwrap();
        assert!(state.revoked_key_ids.read().await.contains("key-chapala-1"));
        drop(state);

        let _ = std::fs::remove_file(&dir);
        let _ = std::fs::remove_file(format!("{path}-wal"));
        let _ = std::fs::remove_file(format!("{path}-shm"));
    }

    #[test]
    fn register_basin_and_key_tx_rolls_back_atomically_on_key_conflict_and_quantizes_coords() {
        let signer = BeaconSigner::from_seed([99u8; 32]);
        let mut store =
            DtkCatalogStore::open_and_migrate(":memory:", "DTK-W01", 1_796_600_000, &signer)
                .unwrap();

        let existing_hash = sha256_hex("dtk_stream_existing_secret");
        store
            .insert_access_control_key(
                "dup-key-id",
                "ExistingClient",
                &existing_hash,
                &["mcp:push".into()],
            )
            .unwrap();

        let rollback_spec = StreamBasinSpec {
            basin_id: "lake:rollback-key-id".into(),
            display_name: "Rollback Lake".into(),
            kind: WaterBodyKind::Lake,
            expected_hz: 1.5,
            approx_lat: Some(20.6789),
            approx_lon: Some(-103.3496),
            approx_country: Some("MX".into()),
        };

        // Duplicate key_id must fail and roll back basin insertion
        let err_key = store.register_basin_and_key_tx(
            &rollback_spec,
            "dup-key-id",
            "OtherClient",
            &sha256_hex("dtk_stream_distinct_secret"),
            &["mcp:push".into()],
        );
        assert!(err_key.is_err());
        assert!(
            !store
                .list_basins()
                .unwrap()
                .iter()
                .any(|b| b.basin_id == "lake:rollback-key-id"),
            "basin upsert must roll back atomically on key_id conflict"
        );

        // Duplicate token_sha256 must fail and roll back basin insertion
        let rollback_spec2 = StreamBasinSpec {
            basin_id: "lake:rollback-hash".into(),
            ..rollback_spec.clone()
        };
        let err_hash = store.register_basin_and_key_tx(
            &rollback_spec2,
            "unique-key-id-2",
            "OtherClient",
            &existing_hash,
            &["mcp:push".into()],
        );
        assert!(err_hash.is_err());
        assert!(
            !store
                .list_basins()
                .unwrap()
                .iter()
                .any(|b| b.basin_id == "lake:rollback-hash"),
            "basin upsert must roll back atomically on key_sha256 conflict"
        );

        // Valid transactional registration persists quantized coordinates and normalizes -0.0
        let valid_spec = StreamBasinSpec {
            basin_id: "lake:quantized-tx".into(),
            display_name: "Quantized Lake".into(),
            kind: WaterBodyKind::Lake,
            expected_hz: 2.0,
            approx_lat: Some(-0.04),
            approx_lon: Some(-103.3496),
            approx_country: Some("MX".into()),
        };
        let persisted = store
            .register_basin_and_key_tx(
                &valid_spec,
                "unique-key-id-3",
                "QuantClient",
                &sha256_hex("dtk_stream_quant_secret"),
                &["mcp:push".into(), "stream:read".into()],
            )
            .unwrap();
        assert_eq!(persisted.approx_lat, Some(0.0));
        assert!(!persisted.approx_lat.unwrap().is_sign_negative());
        assert!((persisted.approx_lon.unwrap() - (-103.3)).abs() < 1e-9);

        let listed = store
            .list_basins()
            .unwrap()
            .into_iter()
            .find(|b| b.basin_id == "lake:quantized-tx")
            .expect("committed basin listed");
        assert_eq!(listed.approx_lat, Some(0.0));
        assert!(!listed.approx_lat.unwrap().is_sign_negative());
        assert!((listed.approx_lon.unwrap() - (-103.3)).abs() < 1e-9);
    }
}
