use crate::catalog::CatalogError;
use crate::queues::{PriorityMessage, QueueIngestItem};
use crate::routes::public::GenesisStatusResponse;
use crate::routes::{now_ms, now_sec};
use crate::state::{AppState, NodeMode};
use digitalterrakey_domain::{
    BasinPulseInput, BasinRegistrationRequest, BasinRegistrationResult, BioSnapshotReceipt,
    SignedBioSnapshotReceipt, SignedCatalogManifest, StreamBasinSpec, StreamDeltaEnvelope,
    WaterBodyKind, DTK_LIVE_TOKEN_PREFIX, DTK_STREAM_TOKEN_PREFIX,
};
use digitalterrakey_ingestors::{FaceCheckRejectReason, IngestMessage};
use digitalterrakey_mcp::{
    BoxFuture, DtkMcpBackend, McpBackendError, McpCallerContext, McpCatalogAndLiveState,
    McpEarthKeyPulse, McpPushPulseInput, McpPushPulseResult, RESOURCE_BASINS_LIVE,
    RESOURCE_CATALOG_V1, RESOURCE_GENESIS, RESOURCE_PULSE_LATEST, RESOURCE_SCHOOL_ACTIVE,
};
use serde_json::{json, Value};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tokio::sync::broadcast;
use tokio::sync::mpsc::error::TrySendError;
use uuid::Uuid;

const PUBLIC_GLOBAL_BASIN_ID: &str = "river:public-global";

pub struct AppMcpAdapter {
    state: Arc<AppState>,
}

impl AppMcpAdapter {
    pub fn new(state: Arc<AppState>) -> Self {
        Self { state }
    }

    async fn ensure_relay_synced(&self) -> Result<(), McpBackendError> {
        if self.is_read_only_relay() && self.state.upstream_catalog.read().await.is_none() {
            return Err(McpBackendError::NotSynced(
                "relay has not yet verified upstream catalog".to_string(),
            ));
        }
        Ok(())
    }

    async fn current_catalog(&self) -> Result<SignedCatalogManifest, McpBackendError> {
        if self.is_read_only_relay() {
            self.state
                .upstream_catalog
                .read()
                .await
                .clone()
                .ok_or_else(|| {
                    McpBackendError::NotSynced(
                        "relay has not yet verified upstream catalog".to_string(),
                    )
                })
        } else {
            Ok(self.state.cached_catalog.read().await.clone())
        }
    }

    async fn lookup_basin_spec(&self, basin_id: &str) -> Option<StreamBasinSpec> {
        let catalog = self.state.cached_catalog.read().await;
        catalog
            .payload
            .basins
            .iter()
            .find(|b| b.basin_id == basin_id)
            .cloned()
    }
}

fn default_public_basin_spec() -> StreamBasinSpec {
    StreamBasinSpec {
        basin_id: PUBLIC_GLOBAL_BASIN_ID.to_string(),
        display_name: "Global Public River".to_string(),
        kind: WaterBodyKind::River,
        expected_hz: 1.0,
        approx_lat: None,
        approx_lon: None,
        approx_country: None,
    }
}

fn has_basin_registration_scope(scopes: &[String]) -> bool {
    scopes.iter().any(|s| {
        s == "*"
            || s == "admin"
            || s.starts_with("admin:")
            || s == "basin"
            || s.starts_with("basin:")
            || s.starts_with("basins:")
    })
}

impl DtkMcpBackend for AppMcpAdapter {
    fn is_read_only_relay(&self) -> bool {
        self.state.config.node_mode == NodeMode::Relay
    }

    fn is_relay_synced(&self) -> BoxFuture<'_, bool> {
        Box::pin(async move {
            if !self.is_read_only_relay() {
                return true;
            }
            self.state.upstream_catalog.read().await.is_some()
        })
    }

    fn push_basin_pulse(
        &self,
        ctx: McpCallerContext,
        req: McpPushPulseInput,
    ) -> BoxFuture<'_, Result<McpPushPulseResult, McpBackendError>> {
        Box::pin(async move {
            if self.is_read_only_relay() {
                return Err(McpBackendError::ForbiddenReadOnly(
                    "relay node is read-only".to_string(),
                ));
            }

            let target_basin_id = req.basin_id.trim().to_string();
            if target_basin_id.is_empty() {
                return Err(McpBackendError::InvalidParams(
                    "basin_id must not be empty".to_string(),
                ));
            }

            let ts_sec = now_sec();
            let ts_ms = now_ms();
            let ip_window_hash = if ctx.ip_window_hash.is_empty() {
                self.state.mmdb.resolve_and_discard(None, ts_sec / 60).0
            } else {
                ctx.ip_window_hash.clone()
            };

            let presented_token = req
                .stream_token
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .or(ctx.bearer_token.as_deref());

            let (leaf_digest, fragment, occurred_at_ms) =
                req.compute_validated_digest_and_fragment(ts_ms)?;

            if let Some(token) = presented_token {
                let (prefix, claims) = self
                    .state
                    .verify_stateless_stream_token(token, Some("mcp:push"), ts_sec)
                    .await
                    .map_err(|err| McpBackendError::Unauthorized(err.message))?;

                if prefix != DTK_STREAM_TOKEN_PREFIX {
                    return Err(McpBackendError::Unauthorized(
                        "expected dtk_stream_* token for basin push".to_string(),
                    ));
                }

                if let Some(ref bound_basin) = claims.basin_id {
                    if bound_basin != &target_basin_id {
                        return Err(McpBackendError::Unauthorized(format!(
                            "stream token is bound to basin '{bound_basin}', not '{target_basin_id}'"
                        )));
                    }
                }

                let spec = match self.lookup_basin_spec(&target_basin_id).await {
                    Some(spec) => spec,
                    None if target_basin_id == PUBLIC_GLOBAL_BASIN_ID => default_public_basin_spec(),
                    None => {
                        return Err(McpBackendError::NotFound(format!(
                            "unknown basin '{target_basin_id}'"
                        )));
                    }
                };

                let basin_pulse = BasinPulseInput {
                    basin_id: spec.basin_id,
                    display_name: spec.display_name,
                    kind: spec.kind,
                    expected_hz: spec.expected_hz,
                    approx_city: ctx.coarse_geo.as_ref().and_then(|g| g.approx_city.clone()),
                    approx_country: ctx
                        .coarse_geo
                        .as_ref()
                        .and_then(|g| g.approx_country.clone())
                        .or(spec.approx_country),
                    approx_lat: ctx
                        .coarse_geo
                        .as_ref()
                        .map(|g| g.approx_lat)
                        .or(spec.approx_lat),
                    approx_lon: ctx
                        .coarse_geo
                        .as_ref()
                        .map(|g| g.approx_lon)
                        .or(spec.approx_lon),
                    leaf_digest,
                    fragment: fragment.clone(),
                    occurred_at_ms,
                };

                match self
                    .state
                    .verified_tx
                    .try_send(PriorityMessage::BasinPulse(basin_pulse))
                {
                    Ok(()) | Err(TrySendError::Closed(_)) => {}
                    Err(TrySendError::Full(_)) => {
                        self.state.mcp_drop_count.fetch_add(1, Ordering::Relaxed);
                        return Err(McpBackendError::QueueFull(
                            "verified ingest queue is full; retry later".to_string(),
                        ));
                    }
                }

                return Ok(McpPushPulseResult {
                    accepted: true,
                    basin_id: target_basin_id,
                    queue_lane: "verified".to_string(),
                    extracted_fragment: fragment,
                    leaf_hash_hex: hex::encode(leaf_digest),
                    coarse_geo: ctx.coarse_geo,
                });
            }

            if target_basin_id != PUBLIC_GLOBAL_BASIN_ID {
                return Err(McpBackendError::Unauthorized(
                    "dtk_stream_* token required for non-public basins".to_string(),
                ));
            }

            let allowed = {
                let mut limiter = self.state.mcp_rate_limiter.lock().await;
                limiter.allow(&ip_window_hash, ts_ms)
            };
            if !allowed {
                self.state
                    .rate_limit_drop_count
                    .fetch_add(1, Ordering::Relaxed);
                return Err(McpBackendError::RateLimited(
                    "public MCP rate limit exceeded; retry shortly or supply a dtk_stream_* token"
                        .to_string(),
                ));
            }

            let spec = self
                .lookup_basin_spec(PUBLIC_GLOBAL_BASIN_ID)
                .await
                .unwrap_or_else(default_public_basin_spec);

            let basin_pulse = BasinPulseInput {
                basin_id: spec.basin_id,
                display_name: spec.display_name,
                kind: spec.kind,
                expected_hz: spec.expected_hz,
                approx_city: ctx.coarse_geo.as_ref().and_then(|g| g.approx_city.clone()),
                approx_country: ctx
                    .coarse_geo
                    .as_ref()
                    .and_then(|g| g.approx_country.clone())
                    .or(spec.approx_country),
                approx_lat: ctx
                    .coarse_geo
                    .as_ref()
                    .map(|g| g.approx_lat)
                    .or(spec.approx_lat),
                approx_lon: ctx
                    .coarse_geo
                    .as_ref()
                    .map(|g| g.approx_lon)
                    .or(spec.approx_lon),
                leaf_digest,
                fragment: fragment.clone(),
                occurred_at_ms,
            };

            match self
                .state
                .public_mcp_tx
                .try_send(PriorityMessage::BasinPulse(basin_pulse))
            {
                Ok(()) | Err(TrySendError::Closed(_)) => {}
                Err(TrySendError::Full(_)) => {
                    self.state.mcp_drop_count.fetch_add(1, Ordering::Relaxed);
                    return Err(McpBackendError::QueueFull(
                        "public MCP ingest queue is full; retry later".to_string(),
                    ));
                }
            }

            Ok(McpPushPulseResult {
                accepted: true,
                basin_id: target_basin_id,
                queue_lane: "public_mcp".to_string(),
                extracted_fragment: fragment,
                leaf_hash_hex: hex::encode(leaf_digest),
                coarse_geo: ctx.coarse_geo,
            })
        })
    }

    fn push_facecheck_pulse(
        &self,
        ctx: McpCallerContext,
        raw_pulse_json: Value,
    ) -> BoxFuture<'_, Result<SignedBioSnapshotReceipt, McpBackendError>> {
        Box::pin(async move {
            if self.is_read_only_relay() {
                return Err(McpBackendError::ForbiddenReadOnly(
                    "relay node is read-only".to_string(),
                ));
            }

            let key_id = ctx.fc_key_id.as_deref().ok_or_else(|| {
                McpBackendError::Unauthorized("missing x-facecheck-key-id".to_string())
            })?;
            let ts = ctx.fc_timestamp.ok_or_else(|| {
                McpBackendError::Unauthorized(
                    "missing or invalid x-facecheck-timestamp".to_string(),
                )
            })?;
            let sig = ctx.fc_signature.as_deref().ok_or_else(|| {
                McpBackendError::Unauthorized("missing x-facecheck-signature".to_string())
            })?;

            // Reserve queue capacity BEFORE verify_and_extract so full queues never burn replay state.
            let permit = match self.state.verified_tx.try_reserve() {
                Ok(permit) => Some(permit),
                Err(TrySendError::Closed(())) => None,
                Err(TrySendError::Full(())) => {
                    self.state.mcp_drop_count.fetch_add(1, Ordering::Relaxed);
                    return Err(McpBackendError::QueueFull(
                        "verified ingest queue is full; retry later".to_string(),
                    ));
                }
            };

            let raw_bytes = serde_json::to_vec(&raw_pulse_json)
                .map_err(|e| McpBackendError::InvalidParams(e.to_string()))?;
            let ts_sec = now_sec();
            let bio = {
                let mut verifier = self.state.facecheck.lock().await;
                verifier.verify_and_extract(key_id, ts, sig, &raw_bytes, ts_sec)
            }
            .map_err(|reason| match reason {
                FaceCheckRejectReason::InvalidSignature => {
                    McpBackendError::Unauthorized("invalid FaceCheck HMAC".to_string())
                }
                FaceCheckRejectReason::ReplayDetected => {
                    McpBackendError::ReplayDetected("timestamp expired or duplicate event".to_string())
                }
                FaceCheckRejectReason::PrivacyViolation => McpBackendError::PrivacyViolation(
                    "FaceCheck payload must contain only pseudonymized 64-hex fish_id and allowed fields".to_string(),
                ),
            })?;

            let (existence_seq, tick_unix_sec, pulse_hash) = {
                let ring = self.state.ring.read().await;
                match ring.latest_envelope() {
                    Some(env) => (
                        env.existence_seq,
                        env.pulse.tick_unix_sec,
                        env.pulse.pulse_hash,
                    ),
                    None => (ring.existence_seq(), ts_sec, hex::encode([0u8; 32])),
                }
            };

            let receipt = BioSnapshotReceipt {
                receipt_id: format!("rcpt-{existence_seq}-{}", Uuid::new_v4()),
                fish_id: bio.fish_id.clone(),
                event_kind: bio.event_kind,
                identity_tier: bio.identity_tier,
                extracted_fragment: bio.fragment.clone(),
                tick_unix_sec,
                pulse_hash,
                occurred_at_ms: bio.occurred_at_ms,
            };

            let signed = self
                .state
                .signer
                .sign_bio_receipt(&receipt)
                .map_err(|e| McpBackendError::Internal(e.to_string()))?;

            if let Some(permit) = permit {
                permit.send(QueueIngestItem::Ingest(IngestMessage::Bio(bio)));
            }

            Ok(signed)
        })
    }

    fn register_basin(
        &self,
        ctx: McpCallerContext,
        req: BasinRegistrationRequest,
    ) -> BoxFuture<'_, Result<BasinRegistrationResult, McpBackendError>> {
        Box::pin(async move {
            if self.is_read_only_relay() {
                return Err(McpBackendError::ForbiddenReadOnly(
                    "relay node is read-only".to_string(),
                ));
            }

            let client_name = if let Some(api_key) = ctx.api_key.as_deref() {
                if self.state.verify_api_key(Some(api_key))
                    || self.state.verify_admin_key(Some(api_key))
                {
                    "api-key-client".to_string()
                } else {
                    return Err(McpBackendError::Unauthorized(
                        "invalid x-api-key for basin registration".to_string(),
                    ));
                }
            } else if let Some(bearer) = ctx.bearer_token.as_deref() {
                let (prefix, claims) = self
                    .state
                    .verify_stateless_stream_token(bearer, None, now_sec())
                    .await
                    .map_err(|err| McpBackendError::Unauthorized(err.message))?;

                if prefix != DTK_LIVE_TOKEN_PREFIX {
                    return Err(McpBackendError::Unauthorized(
                        "dtk_live_* token required for basin registration".to_string(),
                    ));
                }
                if !has_basin_registration_scope(&claims.scopes) {
                    return Err(McpBackendError::Unauthorized(
                        "dtk_live_* token lacks admin or basin registration scope".to_string(),
                    ));
                }
                if claims.client_name.trim().is_empty() {
                    "dtk-live-client".to_string()
                } else {
                    claims.client_name
                }
            } else {
                return Err(McpBackendError::Unauthorized(
                    "valid x-api-key or dtk_live_* bearer token required for basin registration"
                        .to_string(),
                ));
            };

            self.state
                .register_basin_and_mint_token(req, &client_name)
                .await
                .map_err(|err| match err {
                    CatalogError::InvalidInput(msg) => McpBackendError::InvalidParams(msg),
                    other => McpBackendError::Internal(other.to_string()),
                })
        })
    }

    fn get_earth_key_pulse(&self) -> BoxFuture<'_, Result<McpEarthKeyPulse, McpBackendError>> {
        Box::pin(async move {
            self.ensure_relay_synced().await?;
            let env = self
                .state
                .ring
                .read()
                .await
                .latest_envelope()
                .ok_or_else(|| {
                    McpBackendError::NotFound("no public pulse emitted yet".to_string())
                })?;
            Ok(McpEarthKeyPulse {
                world_id: env.world_id,
                existence_seq: env.existence_seq,
                genesis_unix_sec: env.genesis_unix_sec,
                elapsed_since_genesis_sec: env.elapsed_since_genesis_sec,
                health_status: env.health_status,
                pulse: env.pulse,
                basins_merkle_root: env.delta.basins_merkle_root,
            })
        })
    }

    fn get_catalog_and_live_state(
        &self,
    ) -> BoxFuture<'_, Result<McpCatalogAndLiveState, McpBackendError>> {
        Box::pin(async move {
            let catalog = self.current_catalog().await?;
            let live_snapshot = self.state.ring.read().await.latest_envelope();
            Ok(McpCatalogAndLiveState {
                catalog,
                live_snapshot,
            })
        })
    }

    fn read_resource(&self, uri: &str) -> BoxFuture<'_, Result<Value, McpBackendError>> {
        let uri = uri.to_string();
        Box::pin(async move {
            self.ensure_relay_synced().await?;
            match uri.as_str() {
                RESOURCE_GENESIS => {
                    let ring = self.state.ring.read().await;
                    let genesis = ring.genesis().clone();
                    let reference_tick = ring
                        .latest_pulse()
                        .map(|p| p.tick_unix_sec)
                        .unwrap_or_else(now_sec);
                    let elapsed_since_genesis_sec = genesis.elapsed_since_genesis(reference_tick);
                    let resp = GenesisStatusResponse {
                        genesis,
                        existence_seq: ring.existence_seq(),
                        elapsed_since_genesis_sec,
                        retained_ring_pulses: ring.retained_pulse_count(),
                    };
                    serde_json::to_value(resp)
                        .map_err(|e| McpBackendError::Internal(e.to_string()))
                }
                RESOURCE_CATALOG_V1 => {
                    let catalog = self.current_catalog().await?;
                    serde_json::to_value(catalog)
                        .map_err(|e| McpBackendError::Internal(e.to_string()))
                }
                RESOURCE_PULSE_LATEST => {
                    let pulse = self
                        .state
                        .ring
                        .read()
                        .await
                        .latest_pulse()
                        .ok_or_else(|| {
                            McpBackendError::NotFound("no public pulse emitted yet".to_string())
                        })?;
                    serde_json::to_value(pulse)
                        .map_err(|e| McpBackendError::Internal(e.to_string()))
                }
                RESOURCE_BASINS_LIVE => {
                    let env = self.state.ring.read().await.latest_envelope();
                    match env {
                        Some(e) => Ok(json!({
                            "existence_seq": e.existence_seq,
                            "tick_unix_sec": e.pulse.tick_unix_sec,
                            "basins_merkle_root": e.delta.basins_merkle_root,
                            "active_basins_count": e.delta.active_basins_count,
                            "active_basins": e.delta.active_basins,
                        })),
                        None => Ok(json!({
                            "existence_seq": 0,
                            "tick_unix_sec": 0,
                            "basins_merkle_root": "",
                            "active_basins_count": 0,
                            "active_basins": [],
                        })),
                    }
                }
                RESOURCE_SCHOOL_ACTIVE => {
                    let env = self.state.ring.read().await.latest_envelope();
                    match env {
                        Some(e) => Ok(json!({
                            "existence_seq": e.existence_seq,
                            "tick_unix_sec": e.pulse.tick_unix_sec,
                            "active_fish_count": e.delta.active_fish_count,
                            "active_school_delta": e.delta.active_school_delta,
                        })),
                        None => Ok(json!({
                            "existence_seq": 0,
                            "tick_unix_sec": 0,
                            "active_fish_count": 0,
                            "active_school_delta": [],
                        })),
                    }
                }
                _ => Err(McpBackendError::NotFound(format!(
                    "unknown resource '{uri}'"
                ))),
            }
        })
    }

    fn subscribe_stream_deltas(&self) -> broadcast::Receiver<StreamDeltaEnvelope> {
        self.state.delta_tx.subscribe()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::queues::VERIFIED_QUEUE_CAPACITY;
    use crate::state::AppConfig;
    use digitalterrakey_domain::{BasinPulseInput, StatelessTokenClaims, TwoCharFragment};
    use hmac::{Hmac, Mac};
    use sha2::Sha256;

    fn sign_fc(secret: &str, ts: i64, body: &[u8]) -> String {
        let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(ts.to_string().as_bytes());
        mac.update(b".");
        mac.update(body);
        hex::encode(mac.finalize().into_bytes())
    }

    #[tokio::test]
    async fn register_basin_accepts_dtk_live_admin_scope_and_rejects_dtk_stream_or_wrong_scope() {
        let state = AppState::new(AppConfig::in_memory_for_test()).unwrap();
        let adapter = state.mcp_backend();
        let now = now_sec();

        let live_admin_tok = state
            .signer
            .mint_stateless_token(
                DTK_LIVE_TOKEN_PREFIX,
                &StatelessTokenClaims {
                    key_id: "live-adm-1".into(),
                    client_name: "basin-registrar".into(),
                    basin_id: None,
                    scopes: vec!["basin:register".into()],
                    issued_at_sec: now,
                    expires_at_sec: Some(now + 300),
                },
            )
            .unwrap();

        let live_bad_scope_tok = state
            .signer
            .mint_stateless_token(
                DTK_LIVE_TOKEN_PREFIX,
                &StatelessTokenClaims {
                    key_id: "live-read-1".into(),
                    client_name: "reader".into(),
                    basin_id: None,
                    scopes: vec!["stream:read".into()],
                    issued_at_sec: now,
                    expires_at_sec: Some(now + 300),
                },
            )
            .unwrap();

        let stream_tok = state
            .signer
            .mint_stateless_token(
                DTK_STREAM_TOKEN_PREFIX,
                &StatelessTokenClaims {
                    key_id: "stream-1".into(),
                    client_name: "stream-client".into(),
                    basin_id: Some("river:public-global".into()),
                    scopes: vec!["*".into()],
                    issued_at_sec: now,
                    expires_at_sec: Some(now + 300),
                },
            )
            .unwrap();

        let req = BasinRegistrationRequest {
            basin_id: "river:lerma-live".into(),
            display_name: "Rio Lerma".into(),
            kind: WaterBodyKind::River,
            expected_hz: 1.0,
            approx_city: None,
            approx_country: Some("MX".into()),
            approx_lat: Some(20.3),
            approx_lon: Some(-103.0),
        };

        // dtk_stream_* cannot register basins
        let err_stream = adapter
            .register_basin(
                McpCallerContext {
                    bearer_token: Some(stream_tok),
                    ..Default::default()
                },
                req.clone(),
            )
            .await
            .unwrap_err();
        assert!(matches!(err_stream, McpBackendError::Unauthorized(_)));

        // dtk_live_* without admin/basin scope cannot register basins
        let err_scope = adapter
            .register_basin(
                McpCallerContext {
                    bearer_token: Some(live_bad_scope_tok),
                    ..Default::default()
                },
                req.clone(),
            )
            .await
            .unwrap_err();
        assert!(matches!(err_scope, McpBackendError::Unauthorized(_)));

        // dtk_live_* with basin:register succeeds
        let reg = adapter
            .register_basin(
                McpCallerContext {
                    bearer_token: Some(live_admin_tok.clone()),
                    ..Default::default()
                },
                req.clone(),
            )
            .await
            .unwrap();
        assert!(reg.stream_token.starts_with(DTK_STREAM_TOKEN_PREFIX));

        // Wrong basin bound token rejected on push_basin_pulse
        let err_bound = adapter
            .push_basin_pulse(
                McpCallerContext {
                    bearer_token: Some(reg.stream_token),
                    ..Default::default()
                },
                McpPushPulseInput {
                    basin_id: "river:public-global".into(),
                    payload_digest_hex: None,
                    payload: Some("wrong-basin".into()),
                    occurred_at_ms: None,
                    stream_token: None,
                },
            )
            .await
            .unwrap_err();
        assert!(matches!(err_bound, McpBackendError::Unauthorized(_)));

        // Revoked dtk_live_* key rejected immediately
        state
            .revoked_key_ids
            .write()
            .await
            .insert("live-adm-1".into());
        let err_revoked = adapter
            .register_basin(
                McpCallerContext {
                    bearer_token: Some(live_admin_tok),
                    ..Default::default()
                },
                req,
            )
            .await
            .unwrap_err();
        assert!(matches!(err_revoked, McpBackendError::Unauthorized(_)));
    }

    #[tokio::test]
    async fn push_facecheck_pulse_reserves_verified_permit_before_consuming_replay_nonce() {
        let state = AppState::new(AppConfig::in_memory_for_test()).unwrap();
        let adapter = state.mcp_backend();

        // Fill verified_tx to capacity
        for i in 0..VERIFIED_QUEUE_CAPACITY {
            state
                .verified_tx
                .try_send(PriorityMessage::BasinPulse(BasinPulseInput {
                    basin_id: "river:public-global".into(),
                    display_name: "Global Public River".into(),
                    kind: WaterBodyKind::River,
                    expected_hz: 1.0,
                    approx_city: None,
                    approx_country: None,
                    approx_lat: None,
                    approx_lon: None,
                    leaf_digest: [u8::try_from(i % 250).unwrap_or(0); 32],
                    fragment: TwoCharFragment::new('1', 'a').unwrap(),
                    occurred_at_ms: 1_796_600_000_000,
                }))
                .unwrap();
        }

        let ts = now_sec();
        let args = json!({
            "fish_id": "a".repeat(64),
            "event_kind": "birth",
            "identity_tier": "kyc_id_verified",
            "event_hash": "non-burning-nonce-1",
            "occurred_at_ms": ts * 1000
        });
        let raw = serde_json::to_vec(&args).unwrap();
        let sig = sign_fc("test-fc-secret", ts, &raw);
        let ctx = McpCallerContext {
            fc_key_id: Some("fc-test".into()),
            fc_timestamp: Some(ts),
            fc_signature: Some(sig),
            ..Default::default()
        };

        // Queue full -> QueueFull AND does NOT burn event_hash in FaceCheckVerifier
        let full_err = adapter
            .push_facecheck_pulse(ctx.clone(), args.clone())
            .await
            .unwrap_err();
        assert!(matches!(full_err, McpBackendError::QueueFull(_)));
        assert_eq!(state.mcp_drop_count.load(Ordering::Relaxed), 1);

        // Drain 1 item -> same nonce now succeeds without ReplayDetected!
        let mut rx = state.verified_rx.lock().await.take().unwrap();
        let _ = rx.recv().await.unwrap();
        let signed = adapter.push_facecheck_pulse(ctx, args).await.unwrap();
        assert_eq!(signed.receipt.event_kind, digitalterrakey_domain::FaceCheckEventKind::Birth);
        digitalterrakey_crypto::verify_bio_receipt(&signed, &state.signer.public_key_hex()).unwrap();
    }

    #[tokio::test]
    async fn push_basin_pulse_rejects_excessive_clock_skew_and_accepts_within_60s() {
        let state = AppState::new(AppConfig::in_memory_for_test()).unwrap();
        let adapter = state.mcp_backend();
        let ts_ms = now_ms();

        for bad_ts in [i64::MAX, i64::MIN, -1, ts_ms + 65_000, ts_ms - 65_000] {
            let err = adapter
                .push_basin_pulse(
                    McpCallerContext::default(),
                    McpPushPulseInput {
                        basin_id: "river:public-global".into(),
                        payload_digest_hex: None,
                        payload: Some("skew-check".into()),
                        occurred_at_ms: Some(bad_ts),
                        stream_token: None,
                    },
                )
                .await
                .unwrap_err();
            assert_eq!(
                err,
                McpBackendError::InvalidParams(
                    "occurred_at_ms exceeds +-60s clock skew tolerance".to_string()
                ),
                "bad timestamp {bad_ts} must be rejected"
            );
        }

        let ok = adapter
            .push_basin_pulse(
                McpCallerContext::default(),
                McpPushPulseInput {
                    basin_id: "river:public-global".into(),
                    payload_digest_hex: None,
                    payload: Some("valid-window".into()),
                    occurred_at_ms: Some(ts_ms),
                    stream_token: None,
                },
            )
            .await
            .unwrap();
        assert!(ok.accepted);
        assert_eq!(ok.queue_lane, "public_mcp");
    }
}
