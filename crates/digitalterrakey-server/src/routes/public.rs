use crate::routes::{now_ms, now_ns, now_sec, reserve_ingest_permit, ApiDoc, HttpError};
use crate::state::{AppState, NodeMode};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use digitalterrakey_crypto::{
    architect_v1_spec_sha256_hex, compute_tide_event_fragment, BuoyMerkleTree,
};

pub const MAX_PROBE_DISCOVERED_PLACES: usize = 50;
use digitalterrakey_domain::{
    ArchitectVersionManifest, BioSnapshotReceipt, BuoyTickState, EcosystemKind, EntropyHealth,
    FishDietWindow, FishProfile, IdentityTier, MerkleInclusionProof, PresenceState,
    ProbeIdentityState, ProbeScanResponse, ProbedPlaceInput, PublicPulse, ReefEcosystem,
    SignedCatalogManifest, SignedPlaceBeacon, SpatialPointZoom, StreamDeltaEnvelope, TideEvent,
    TideSourceKind, WaterType, WorldGenesis, ARCHITECT_VERSION,
};
use serde::{Deserialize, Serialize};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tokio::sync::mpsc::Sender;
use utoipa::{IntoParams, OpenApi, ToSchema};

#[derive(Serialize, ToSchema)]
pub struct WellKnownResponse {
    pub architect_version: String,
    pub spec_sha256: String,
    pub beacon_public_key_hex: String,
    pub stream_ws: String,
    pub openapi: String,
}

#[derive(Serialize, ToSchema)]
pub struct HealthResponse {
    pub architect_version: String,
    pub entropy_health: EntropyHealth,
    pub active_buoys: usize,
    pub last_tick_unix_sec: i64,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct HealthMetricsResponse {
    pub existence_seq: u64,
    pub elapsed_since_genesis_sec: u64,
    pub active_buoys: usize,
    pub active_basins: usize,
    pub active_fish: usize,
    pub physical_queue_depth: usize,
    pub verified_queue_depth: usize,
    pub public_mcp_queue_depth: usize,
    pub rate_limited_drops: u64,
    pub mcp_queue_drops: u64,
    pub archive_pulses_to_sqlite: bool,
    pub node_mode: String,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct GenesisStatusResponse {
    pub genesis: WorldGenesis,
    pub existence_seq: u64,
    pub elapsed_since_genesis_sec: u64,
    pub retained_ring_pulses: usize,
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ReefQuery {
    pub water_type: Option<WaterType>,
    pub ecosystem_kind: Option<EcosystemKind>,
    pub presence_state: Option<PresenceState>,
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct FishSnapshotQuery {
    pub from_ms: Option<i64>,
    pub to_ms: Option<i64>,
    pub identity_tier: Option<IdentityTier>,
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct FishProfileQuery {
    pub window: Option<FishDietWindow>,
    pub from_ms: Option<i64>,
    pub to_ms: Option<i64>,
}

#[derive(Deserialize, ToSchema)]
pub struct ProbeScanRequest {
    pub lat: f64,
    pub lon: f64,
    pub zoom: f64,
    #[serde(default = "default_radius_m")]
    pub radius_m: f64,
    #[serde(default)]
    pub actor_fish_id: Option<String>,
    #[serde(default)]
    pub discovered_places: Vec<ProbedPlaceInput>,
}

fn default_radius_m() -> f64 {
    500.0
}

fn is_valid_hex64(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn validate_fish_id(fish_id: &str) -> Result<(), HttpError> {
    if !is_valid_hex64(fish_id) {
        return Err(HttpError::new(
            StatusCode::BAD_REQUEST,
            "INVALID_FISH_ID",
            "expected pseudonymized 64-char lowercase hex fish_id",
        ));
    }
    Ok(())
}

async fn ensure_relay_synced(state: &AppState) -> Result<(), HttpError> {
    if state.config.node_mode == NodeMode::Relay && state.upstream_catalog.read().await.is_none() {
        return Err(HttpError::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "RELAY_NOT_SYNCED",
            "relay has not yet verified upstream catalog",
        ));
    }
    Ok(())
}

const FAVICON_SVG: &str = include_str!("../../../../web/favicon.svg");
const LOGO_SVG: &str = include_str!("../../../../web/logo.svg");

/// Serves the official DigitalTerraKey favicon SVG for service instances.
pub async fn favicon_svg() -> ([(axum::http::header::HeaderName, &'static str); 1], &'static str) {
    ([(axum::http::header::CONTENT_TYPE, "image/svg+xml; charset=utf-8")], FAVICON_SVG)
}

/// Serves the official DigitalTerraKey transparent emblem SVG.
pub async fn logo_svg() -> ([(axum::http::header::HeaderName, &'static str); 1], &'static str) {
    ([(axum::http::header::CONTENT_TYPE, "image/svg+xml; charset=utf-8")], LOGO_SVG)
}

#[utoipa::path(get, path = "/.well-known/digitalterrakey.json", responses((status = 200, body = WellKnownResponse)))]
pub async fn well_known(
    State(state): State<Arc<AppState>>,
) -> Result<Json<WellKnownResponse>, HttpError> {
    ensure_relay_synced(&state).await?;
    let beacon_public_key_hex = match state.config.node_mode {
        NodeMode::Primary => state.signer.public_key_hex(),
        NodeMode::Relay => state
            .ring
            .read()
            .await
            .genesis()
            .beacon_pubkey_hex
            .clone(),
    };
    Ok(Json(WellKnownResponse {
        architect_version: ARCHITECT_VERSION.to_string(),
        spec_sha256: architect_v1_spec_sha256_hex(),
        beacon_public_key_hex,
        stream_ws: "/v1/stream".into(),
        openapi: "/v1/openapi.json".into(),
    }))
}

#[utoipa::path(get, path = "/v1/openapi.json", responses((status = 200, description = "OpenAPI 3.1 JSON specification", content_type = "application/json")))]
pub async fn openapi_json() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}

#[utoipa::path(get, path = "/v1/architect/versions", responses((status = 200, body = Vec<ArchitectVersionManifest>)))]
pub async fn architect_versions(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<ArchitectVersionManifest>>, HttpError> {
    let list = state
        .store
        .lock()
        .await
        .list_architect_versions()
        .map_err(HttpError::db)?;
    Ok(Json(list))
}

#[utoipa::path(get, path = "/v1/health", responses((status = 200, body = HealthResponse)))]
pub async fn health(State(state): State<Arc<AppState>>) -> Json<HealthResponse> {
    if state.config.node_mode == NodeMode::Relay {
        let ring = state.ring.read().await;
        let (entropy_health, active_buoys, last_tick_unix_sec) = match ring.latest_pulse() {
            Some(pulse) => {
                let buoys = ring
                    .buoys_for_tick(pulse.tick_unix_sec)
                    .map_or(0, |b| b.len());
                (pulse.health_status, buoys, pulse.tick_unix_sec)
            }
            None => (EntropyHealth::Degraded, 0, 0),
        };
        return Json(HealthResponse {
            architect_version: ARCHITECT_VERSION.to_string(),
            entropy_health,
            active_buoys,
            last_tick_unix_sec,
        });
    }
    let wave = state.wave.lock().await;
    let last_tick = *state.last_tick.lock().await;
    Json(HealthResponse {
        architect_version: ARCHITECT_VERSION.to_string(),
        entropy_health: wave.current_health(),
        active_buoys: wave.buoy_states().len(),
        last_tick_unix_sec: last_tick,
    })
}

fn channel_depth<T>(tx: &Sender<T>) -> usize {
    if tx.is_closed() {
        0
    } else {
        tx.max_capacity().saturating_sub(tx.capacity())
    }
}

#[utoipa::path(get, path = "/v1/health/metrics", responses((status = 200, body = HealthMetricsResponse)))]
pub async fn health_metrics(State(state): State<Arc<AppState>>) -> Json<HealthMetricsResponse> {
    let (existence_seq, elapsed_since_genesis_sec, envelope_counts) = {
        let ring = state.ring.read().await;
        let genesis = ring.genesis();
        let ref_tick = ring
            .latest_pulse()
            .map(|p| p.tick_unix_sec)
            .unwrap_or_else(now_sec);
        let elapsed = genesis.elapsed_since_genesis(ref_tick);
        let counts = ring.latest_envelope().map(|env| {
            (
                env.delta.active_buoys_count,
                env.delta.active_basins_count,
                env.delta.active_fish_count,
            )
        });
        (ring.existence_seq(), elapsed, counts)
    };

    let (active_buoys, active_basins, active_fish) = match envelope_counts {
        Some(counts) => counts,
        None if state.config.node_mode == NodeMode::Relay => (0, 0, 0),
        None => {
            let wave = state.wave.lock().await;
            (wave.buoy_states().len(), wave.active_basins_len(), 0)
        }
    };

    let node_mode = match state.config.node_mode {
        NodeMode::Primary => "primary",
        NodeMode::Relay => "relay",
    }
    .to_string();

    Json(HealthMetricsResponse {
        existence_seq,
        elapsed_since_genesis_sec,
        active_buoys,
        active_basins,
        active_fish,
        physical_queue_depth: channel_depth(&state.ingest_tx),
        verified_queue_depth: channel_depth(&state.verified_tx),
        public_mcp_queue_depth: channel_depth(&state.public_mcp_tx),
        rate_limited_drops: state.rate_limit_drop_count.load(Ordering::Relaxed),
        mcp_queue_drops: state.mcp_drop_count.load(Ordering::Relaxed),
        archive_pulses_to_sqlite: state.config.archive_pulses_to_sqlite,
        node_mode,
    })
}

#[utoipa::path(get, path = "/v1/buoys", responses((status = 200, body = Vec<BuoyTickState>)))]
pub async fn buoys(State(state): State<Arc<AppState>>) -> Json<Vec<BuoyTickState>> {
    if state.config.node_mode == NodeMode::Relay {
        let ring = state.ring.read().await;
        let buoys = ring
            .latest_pulse()
            .and_then(|p| ring.buoys_for_tick(p.tick_unix_sec))
            .unwrap_or_default();
        return Json(buoys);
    }
    Json(state.wave.lock().await.buoy_states())
}

#[utoipa::path(get, path = "/v1/genesis", responses((status = 200, body = GenesisStatusResponse)))]
pub async fn get_genesis(
    State(state): State<Arc<AppState>>,
) -> Result<Json<GenesisStatusResponse>, HttpError> {
    ensure_relay_synced(&state).await?;
    let ring = state.ring.read().await;
    let genesis = ring.genesis().clone();
    let reference_tick = ring
        .latest_pulse()
        .map(|p| p.tick_unix_sec)
        .unwrap_or_else(now_sec);
    let elapsed_since_genesis_sec = genesis.elapsed_since_genesis(reference_tick);
    Ok(Json(GenesisStatusResponse {
        genesis,
        existence_seq: ring.existence_seq(),
        elapsed_since_genesis_sec,
        retained_ring_pulses: ring.retained_pulse_count(),
    }))
}

#[utoipa::path(get, path = "/v1/catalog/v1", responses((status = 200, body = SignedCatalogManifest)))]
pub async fn get_catalog_v1(
    State(state): State<Arc<AppState>>,
) -> Result<Json<SignedCatalogManifest>, HttpError> {
    if state.config.node_mode == NodeMode::Relay {
        let manifest = state
            .upstream_catalog
            .read()
            .await
            .clone()
            .ok_or_else(|| {
                HttpError::new(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "RELAY_NOT_SYNCED",
                    "relay has not yet verified upstream catalog",
                )
            })?;
        return Ok(Json(manifest));
    }
    Ok(Json(state.cached_catalog.read().await.clone()))
}

#[utoipa::path(get, path = "/v1/stream/snapshot", responses((status = 200, body = StreamDeltaEnvelope)))]
pub async fn stream_snapshot(
    State(state): State<Arc<AppState>>,
) -> Result<Json<StreamDeltaEnvelope>, HttpError> {
    let envelope = state
        .ring
        .read()
        .await
        .latest_envelope()
        .ok_or_else(|| {
            HttpError::new(
                StatusCode::NOT_FOUND,
                "NO_PULSE_YET",
                "no public pulse emitted yet",
            )
        })?;
    Ok(Json(envelope))
}

#[utoipa::path(get, path = "/v1/beacon/latest", responses((status = 200, body = PublicPulse)))]
pub async fn beacon_latest(
    State(state): State<Arc<AppState>>,
) -> Result<Json<PublicPulse>, HttpError> {
    if let Some(pulse) = state.ring.read().await.latest_pulse() {
        return Ok(Json(pulse));
    }
    if state.config.archive_pulses_to_sqlite {
        if let Some(pulse) = state
            .store
            .lock()
            .await
            .get_latest_pulse()
            .map_err(HttpError::db)?
        {
            return Ok(Json(pulse));
        }
    }
    Err(HttpError::new(
        StatusCode::NOT_FOUND,
        "NO_PULSE_YET",
        "no public pulse emitted yet",
    ))
}

#[utoipa::path(
    get,
    path = "/v1/beacon/{tick}",
    params(("tick" = i64, Path, description = "Unix timestamp in seconds for the beacon tick")),
    responses((status = 200, body = PublicPulse))
)]
pub async fn beacon_by_tick(
    State(state): State<Arc<AppState>>,
    Path(tick): Path<i64>,
) -> Result<Json<PublicPulse>, HttpError> {
    if let Some(pulse) = state.ring.read().await.pulse_by_tick(tick) {
        return Ok(Json(pulse));
    }
    if state.config.archive_pulses_to_sqlite {
        if let Some((pulse, _)) = state
            .store
            .lock()
            .await
            .get_pulse_and_leaves(tick)
            .map_err(HttpError::db)?
        {
            return Ok(Json(pulse));
        }
    }
    Err(HttpError::new(
        StatusCode::NOT_FOUND,
        "PULSE_NOT_FOUND",
        "tick not found",
    ))
}

#[utoipa::path(
    get,
    path = "/v1/beacon/{tick}/proof/{buoy_id}",
    params(
        ("tick" = i64, Path, description = "Unix timestamp in seconds for the beacon tick"),
        ("buoy_id" = String, Path, description = "Buoy identifier")
    ),
    responses((status = 200, body = MerkleInclusionProof))
)]
pub async fn beacon_proof(
    State(state): State<Arc<AppState>>,
    Path((tick, buoy_id)): Path<(i64, String)>,
) -> Result<Json<MerkleInclusionProof>, HttpError> {
    let leaves = state.ring.read().await.buoys_for_tick(tick);
    let leaves = match leaves {
        Some(l) => l,
        None if state.config.archive_pulses_to_sqlite => {
            let (_, l) = state
                .store
                .lock()
                .await
                .get_pulse_and_leaves(tick)
                .map_err(HttpError::db)?
                .ok_or_else(|| {
                    HttpError::new(StatusCode::NOT_FOUND, "PULSE_NOT_FOUND", "tick not found")
                })?;
            l
        }
        None => {
            return Err(HttpError::new(
                StatusCode::NOT_FOUND,
                "PULSE_NOT_FOUND",
                "tick not found",
            ));
        }
    };
    let tree = BuoyMerkleTree::from_buoy_states(&leaves);
    let proof = tree.proof_for_buoy(tick, &buoy_id).ok_or_else(|| {
        HttpError::new(
            StatusCode::NOT_FOUND,
            "BUOY_NOT_IN_TICK",
            "buoy not in pulse",
        )
    })?;
    Ok(Json(proof))
}

#[utoipa::path(get, path = "/v1/reefs", params(ReefQuery), responses((status = 200, body = Vec<ReefEcosystem>)))]
pub async fn list_reefs(
    State(state): State<Arc<AppState>>,
    Query(q): Query<ReefQuery>,
) -> Result<Json<Vec<ReefEcosystem>>, HttpError> {
    let reefs = state
        .store
        .lock()
        .await
        .list_reefs(q.water_type, q.ecosystem_kind, q.presence_state)
        .map_err(HttpError::db)?;
    Ok(Json(reefs))
}

#[utoipa::path(
    get,
    path = "/v1/fish/{fish_id}/snapshots",
    params(
        ("fish_id" = String, Path, description = "Pseudonymized 64-char lowercase hex fish_id"),
        FishSnapshotQuery
    ),
    responses((status = 200, body = Vec<BioSnapshotReceipt>))
)]
pub async fn list_fish_snapshots(
    State(state): State<Arc<AppState>>,
    Path(fish_id): Path<String>,
    Query(q): Query<FishSnapshotQuery>,
) -> Result<Json<Vec<BioSnapshotReceipt>>, HttpError> {
    validate_fish_id(&fish_id)?;
    let snaps = state
        .store
        .lock()
        .await
        .list_fish_snapshots(&fish_id, q.from_ms, q.to_ms, q.identity_tier)
        .map_err(HttpError::db)?;
    Ok(Json(snaps))
}

#[utoipa::path(post, path = "/v1/probe/scan", request_body = ProbeScanRequest, responses((status = 200, body = ProbeScanResponse)))]
pub async fn probe_scan(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ProbeScanRequest>,
) -> Result<Json<ProbeScanResponse>, HttpError> {
    let pt = SpatialPointZoom::new(req.lat, req.lon, req.zoom)
        .map_err(|e| HttpError::new(StatusCode::BAD_REQUEST, "INVALID_COORDINATES", e.to_string()))?;
    if req.discovered_places.len() > MAX_PROBE_DISCOVERED_PLACES {
        return Err(HttpError::new(
            StatusCode::BAD_REQUEST,
            "PAYLOAD_TOO_LARGE",
            "discovered_places exceeds maximum of 50 per scan",
        ));
    }
    for p in &req.discovered_places {
        let _ = SpatialPointZoom::new(p.lat, p.lon, pt.zoom).map_err(|e| {
            HttpError::new(
                StatusCode::BAD_REQUEST,
                "INVALID_COORDINATES",
                e.to_string(),
            )
        })?;
    }

    let permit = reserve_ingest_permit(&state.ingest_tx)?;
    let radius_m = req.radius_m.clamp(10.0, 50_000.0);
    let ts_ms = now_ms();
    let ts_ns = now_ns();

    let ((probe_identity_state, resolved_fish_id), reefs) = {
        let store = state.store.lock().await;
        let actor = match req.actor_fish_id {
            Some(ref fid) if is_valid_hex64(fid) => {
                match store.get_fish_profile(fid, FishDietWindow::Day, ts_ms, None, None) {
                    Ok(Some(prof)) => {
                        let st = match prof.identity_tier {
                            IdentityTier::KycIdVerified => ProbeIdentityState::FacecheckKycVerified,
                            IdentityTier::BiometricOnly => ProbeIdentityState::FacecheckBiometric,
                            IdentityTier::Unverified => ProbeIdentityState::AnonymousDigital,
                        };
                        (st, Some(prof.fish_id))
                    }
                    _ => (ProbeIdentityState::AnonymousDigital, None),
                }
            }
            _ => (ProbeIdentityState::AnonymousDigital, None),
        };
        for p in &req.discovered_places {
            store
                .upsert_probed_reef(
                    &p.place_id,
                    &p.name,
                    p.lat,
                    p.lon,
                    p.has_website,
                    p.has_app,
                    ts_ms,
                )
                .map_err(HttpError::db)?;
        }
        let reefs = store.list_reefs(None, None, None).map_err(HttpError::db)?;
        (actor, reefs)
    };
    let tick = *state.last_tick.lock().await;
    let pulse_hash = *state.last_pulse_hash.lock().await;

    let mut out = Vec::new();
    for r in reefs {
        let dist_m = digitalterrakey_wave::haversine_km(pt.lat, pt.lon, r.lat, r.lon) * 1000.0;
        if dist_m > radius_m {
            continue;
        }
        let qk = digitalterrakey_wave::encode_quadkey(r.lat, r.lon, pt.zoom);
        let (digest, frag, sig_hex) = state.signer.sign_place_probe(
            &r.reef_id,
            &r.name,
            qk,
            r.presence_state,
            tick,
            &pulse_hash,
        );
        out.push(SignedPlaceBeacon {
            place_id: r.reef_id,
            name: r.name,
            lat: r.lat,
            lon: r.lon,
            distance_m: dist_m,
            quadkey: qk,
            presence_state: r.presence_state,
            niche_alert: r.presence_state == PresenceState::PhysicalOnly,
            architect_version: ARCHITECT_VERSION.to_string(),
            tick_unix_sec: tick,
            place_hash_hex: hex::encode(digest),
            fragment: frag,
            signature_hex: sig_hex,
        });
    }
    out.sort_by(|a, b| a.distance_m.total_cmp(&b.distance_m));
    if let Some(permit) = permit {
        if let Some(closest) = out.first() {
            permit.send(digitalterrakey_ingestors::IngestMessage::Tide(TideEvent {
                source_kind: TideSourceKind::PlayerProbe,
                source_id: closest.place_id.clone(),
                lat: Some(closest.lat),
                lon: Some(closest.lon),
                fetched_at_ns: ts_ns,
                fragment: closest.fragment.clone(),
            }));
        } else if let Some(first_disc) = req.discovered_places.first() {
            let frag = compute_tide_event_fragment(
                &first_disc.place_id,
                first_disc.name.as_bytes(),
                ts_ns,
            );
            permit.send(digitalterrakey_ingestors::IngestMessage::Tide(TideEvent {
                source_kind: TideSourceKind::PlayerProbe,
                source_id: first_disc.place_id.clone(),
                lat: Some(first_disc.lat),
                lon: Some(first_disc.lon),
                fetched_at_ns: ts_ns,
                fragment: frag,
            }));
        }
    }
    Ok(Json(ProbeScanResponse {
        probe_identity_state,
        resolved_fish_id,
        places: out,
    }))
}

#[utoipa::path(
    get,
    path = "/v1/fish/{fish_id}/profile",
    params(
        ("fish_id" = String, Path, description = "Pseudonymized 64-char lowercase hex fish_id"),
        FishProfileQuery
    ),
    responses((status = 200, body = FishProfile))
)]
pub async fn get_fish_profile(
    State(state): State<Arc<AppState>>,
    Path(fish_id): Path<String>,
    Query(q): Query<FishProfileQuery>,
) -> Result<Json<FishProfile>, HttpError> {
    validate_fish_id(&fish_id)?;
    let window = q.window.unwrap_or(FishDietWindow::Day);
    let last_tick_ms = (*state.last_tick.lock().await).saturating_mul(1000);
    let effective_now_ms = now_ms().max(last_tick_ms);
    let profile = state
        .store
        .lock()
        .await
        .get_fish_profile(&fish_id, window, effective_now_ms, q.from_ms, q.to_ms)
        .map_err(HttpError::db)?
        .ok_or_else(|| {
            HttpError::new(StatusCode::NOT_FOUND, "FISH_NOT_FOUND", "fish_id not found")
        })?;
    Ok(Json(profile))
}
