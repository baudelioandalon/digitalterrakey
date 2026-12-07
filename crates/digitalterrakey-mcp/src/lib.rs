pub mod protocol;
pub mod router;

pub use protocol::{
    is_known_resource_uri, map_backend_error, resource_definitions, tool_definitions,
    CallToolResult, JsonRpcErrorObject, JsonRpcRequest, JsonRpcResponse, McpResourceDefinition,
    McpToolAnnotations, McpToolDefinition, ReadResourceResult, ResourceContentItem,
    ToolTextContent, JSONRPC_INTERNAL_ERROR, JSONRPC_INVALID_PARAMS, JSONRPC_INVALID_REQUEST,
    JSONRPC_METHOD_NOT_FOUND, JSONRPC_PARSE_ERROR, MCP_ERR_INGEST_QUEUE_FULL, MCP_ERR_NOT_FOUND,
    MCP_ERR_PRIVACY_VIOLATION, MCP_ERR_RATE_LIMITED, MCP_ERR_RELAY_NOT_SYNCED,
    MCP_ERR_RELAY_READ_ONLY, MCP_ERR_REPLAY_DETECTED, MCP_ERR_UNAUTHORIZED, MCP_PROTOCOL_VERSION,
    MCP_SERVER_NAME, MCP_SERVER_VERSION, RESOURCE_BASINS_LIVE, RESOURCE_CATALOG_V1,
    RESOURCE_GENESIS, RESOURCE_PULSE_LATEST, RESOURCE_SCHOOL_ACTIVE,
    TOOL_GET_CATALOG_AND_LIVE_STATE, TOOL_GET_EARTH_KEY_PULSE, TOOL_PUSH_FACECHECK_PULSE,
    TOOL_PUSH_PULSE, TOOL_REGISTER_BASIN,
};
pub use router::{
    handle_mcp_get_sse, handle_mcp_post, handle_mcp_post_with_context, mcp_router,
    process_jsonrpc_request,
};

use axum::http::{header::AUTHORIZATION, HeaderMap};
use digitalterrakey_crypto::{compute_basin_leaf_digest, extract_two_char_from_digest};
use digitalterrakey_domain::{
    BasinRegistrationRequest, BasinRegistrationResult, EntropyHealth, PublicPulse,
    SignedBioSnapshotReceipt, SignedCatalogManifest, StreamDeltaEnvelope, TwoCharFragment,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use tokio::sync::broadcast;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct McpCoarseGeo {
    pub approx_city: Option<String>,
    pub approx_country: Option<String>,
    pub approx_lat: f64,
    pub approx_lon: f64,
    pub quadkey_z9: u64,
    pub precision_km: f64,
}

#[derive(Clone, Default, PartialEq)]
pub struct McpCallerContext {
    pub ip_window_hash: String,
    pub coarse_geo: Option<McpCoarseGeo>,
    pub bearer_token: Option<String>,
    pub api_key: Option<String>,
    pub fc_key_id: Option<String>,
    pub fc_timestamp: Option<i64>,
    pub fc_signature: Option<String>,
}

impl fmt::Debug for McpCallerContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("McpCallerContext")
            .field("ip_window_hash", &self.ip_window_hash)
            .field("coarse_geo", &self.coarse_geo)
            .field("has_bearer_token", &self.bearer_token.is_some())
            .field("has_api_key", &self.api_key.is_some())
            .field("fc_key_id", &self.fc_key_id)
            .field("fc_timestamp", &self.fc_timestamp)
            .field("has_fc_signature", &self.fc_signature.is_some())
            .finish()
    }
}

impl McpCallerContext {
    /// Extracts auth and FaceCheck HMAC headers from an HTTP request without
    /// retaining any raw IP addresses or PII.
    pub fn from_headers(headers: &HeaderMap) -> Self {
        let bearer_token = headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|raw| {
                let trimmed = raw.trim();
                if trimmed.len() >= 7 && trimmed[..7].eq_ignore_ascii_case("bearer ") {
                    let tok = trimmed[7..].trim();
                    if !tok.is_empty() {
                        return Some(tok.to_string());
                    }
                }
                None
            });

        let header_str = |name: &str| -> Option<String> {
            headers
                .get(name)
                .and_then(|v| v.to_str().ok())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        };

        let fc_timestamp = header_str("x-facecheck-timestamp").and_then(|s| s.parse::<i64>().ok());

        Self {
            ip_window_hash: String::new(),
            coarse_geo: None,
            bearer_token,
            api_key: header_str("x-api-key"),
            fc_key_id: header_str("x-facecheck-key-id"),
            fc_timestamp,
            fc_signature: header_str("x-facecheck-signature"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpBackendError {
    RateLimited(String),
    Unauthorized(String),
    ForbiddenReadOnly(String),
    ReplayDetected(String),
    PrivacyViolation(String),
    QueueFull(String),
    NotSynced(String),
    NotFound(String),
    InvalidParams(String),
    Internal(String),
}

impl fmt::Display for McpBackendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RateLimited(m) => write!(f, "rate limited: {m}"),
            Self::Unauthorized(m) => write!(f, "unauthorized: {m}"),
            Self::ForbiddenReadOnly(m) => write!(f, "relay read-only: {m}"),
            Self::ReplayDetected(m) => write!(f, "replay detected: {m}"),
            Self::PrivacyViolation(m) => write!(f, "privacy violation: {m}"),
            Self::QueueFull(m) => write!(f, "queue full: {m}"),
            Self::NotSynced(m) => write!(f, "relay not synced: {m}"),
            Self::NotFound(m) => write!(f, "not found: {m}"),
            Self::InvalidParams(m) => write!(f, "invalid params: {m}"),
            Self::Internal(m) => write!(f, "internal error: {m}"),
        }
    }
}

impl std::error::Error for McpBackendError {}

fn default_public_basin_id() -> String {
    "river:public-global".to_string()
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct McpPushPulseInput {
    #[serde(default = "default_public_basin_id")]
    pub basin_id: String,
    #[serde(default)]
    pub payload_digest_hex: Option<String>,
    #[serde(default)]
    pub payload: Option<String>,
    #[serde(default)]
    pub occurred_at_ms: Option<i64>,
    #[serde(default)]
    pub stream_token: Option<String>,
}

impl fmt::Debug for McpPushPulseInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("McpPushPulseInput")
            .field("basin_id", &self.basin_id)
            .field("payload_digest_hex", &self.payload_digest_hex)
            .field("has_payload", &self.payload.is_some())
            .field("occurred_at_ms", &self.occurred_at_ms)
            .field("has_stream_token", &self.stream_token.is_some())
            .finish()
    }
}

pub const BASIN_PULSE_MAX_CLOCK_SKEW_MS: i64 = 60_000;

impl McpPushPulseInput {
    fn digest_and_fragment_at(&self, occurred_at_ms: i64) -> ([u8; 32], TwoCharFragment) {
        let payload_bytes = self
            .payload_digest_hex
            .as_deref()
            .or(self.payload.as_deref())
            .unwrap_or("pulse")
            .as_bytes();
        let digest = compute_basin_leaf_digest(&self.basin_id, payload_bytes, occurred_at_ms);
        let fragment = extract_two_char_from_digest(&digest);
        (digest, fragment)
    }

    /// Computes the deterministic 32-byte BLAKE3 leaf digest and 2-char
    /// fragment (`0-9` + `a-f`) without retaining raw payload bytes.
    pub fn compute_digest_and_fragment(
        &self,
        fallback_occurred_at_ms: i64,
    ) -> ([u8; 32], TwoCharFragment, i64) {
        let occurred_at_ms = self.occurred_at_ms.unwrap_or(fallback_occurred_at_ms);
        let (digest, fragment) = self.digest_and_fragment_at(occurred_at_ms);
        (digest, fragment, occurred_at_ms)
    }

    /// Validates an optional client `occurred_at_ms` against `server_now_ms`
    /// (`+-60_000 ms` clock skew tolerance) and returns the clamped effective
    /// timestamp, leaf digest, and 2-char fragment.
    pub fn compute_validated_digest_and_fragment(
        &self,
        server_now_ms: i64,
    ) -> Result<([u8; 32], TwoCharFragment, i64), McpBackendError> {
        let skew_limit = BASIN_PULSE_MAX_CLOCK_SKEW_MS as u64;
        let effective_ts_ms = match self.occurred_at_ms {
            Some(client_ms) => {
                if client_ms < 0 || client_ms.abs_diff(server_now_ms) > skew_limit {
                    return Err(McpBackendError::InvalidParams(
                        "occurred_at_ms exceeds +-60s clock skew tolerance".to_string(),
                    ));
                }
                client_ms.clamp(
                    server_now_ms.saturating_sub(BASIN_PULSE_MAX_CLOCK_SKEW_MS),
                    server_now_ms.saturating_add(BASIN_PULSE_MAX_CLOCK_SKEW_MS),
                )
            }
            None => server_now_ms,
        };
        let (digest, fragment) = self.digest_and_fragment_at(effective_ts_ms);
        Ok((digest, fragment, effective_ts_ms))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct McpPushPulseResult {
    pub accepted: bool,
    pub basin_id: String,
    pub queue_lane: String,
    pub extracted_fragment: TwoCharFragment,
    pub leaf_hash_hex: String,
    pub coarse_geo: Option<McpCoarseGeo>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct McpEarthKeyPulse {
    pub world_id: String,
    pub existence_seq: u64,
    pub genesis_unix_sec: i64,
    pub elapsed_since_genesis_sec: u64,
    pub health_status: EntropyHealth,
    pub pulse: PublicPulse,
    pub basins_merkle_root: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct McpCatalogAndLiveState {
    pub catalog: SignedCatalogManifest,
    pub live_snapshot: Option<StreamDeltaEnvelope>,
}

pub trait DtkMcpBackend: Send + Sync + 'static {
    fn is_read_only_relay(&self) -> bool;

    fn is_relay_synced(&self) -> BoxFuture<'_, bool>;

    fn push_basin_pulse(
        &self,
        ctx: McpCallerContext,
        req: McpPushPulseInput,
    ) -> BoxFuture<'_, Result<McpPushPulseResult, McpBackendError>>;

    fn push_facecheck_pulse(
        &self,
        ctx: McpCallerContext,
        raw_pulse_json: Value,
    ) -> BoxFuture<'_, Result<SignedBioSnapshotReceipt, McpBackendError>>;

    fn register_basin(
        &self,
        ctx: McpCallerContext,
        req: BasinRegistrationRequest,
    ) -> BoxFuture<'_, Result<BasinRegistrationResult, McpBackendError>>;

    fn get_earth_key_pulse(&self) -> BoxFuture<'_, Result<McpEarthKeyPulse, McpBackendError>>;

    fn get_catalog_and_live_state(
        &self,
    ) -> BoxFuture<'_, Result<McpCatalogAndLiveState, McpBackendError>>;

    fn read_resource(&self, uri: &str) -> BoxFuture<'_, Result<Value, McpBackendError>>;

    fn subscribe_stream_deltas(&self) -> broadcast::Receiver<StreamDeltaEnvelope>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use futures_util::StreamExt;
    use serde_json::{json, Value};
    use std::sync::Arc;
    use tokio::sync::broadcast;
    use tower::ServiceExt;

    struct MockMcpBackend {
        read_only_relay: bool,
        relay_synced: bool,
        delta_tx: broadcast::Sender<digitalterrakey_domain::StreamDeltaEnvelope>,
    }

    impl MockMcpBackend {
        fn new(read_only_relay: bool, relay_synced: bool) -> Self {
            let (delta_tx, _) = broadcast::channel(16);
            Self {
                read_only_relay,
                relay_synced,
                delta_tx,
            }
        }
    }

    fn sample_genesis() -> digitalterrakey_domain::WorldGenesis {
        digitalterrakey_domain::WorldGenesis {
            world_id: digitalterrakey_domain::DEFAULT_WORLD_ID.to_string(),
            architect_version: digitalterrakey_domain::ARCHITECT_VERSION.to_string(),
            catalog_version: digitalterrakey_domain::DTK_CATALOG_VERSION.to_string(),
            spec_sha256: "a".repeat(64),
            genesis_unix_sec: 1_796_600_000,
            beacon_pubkey_hex: "b".repeat(64),
        }
    }

    fn sample_pulse() -> digitalterrakey_domain::PublicPulse {
        digitalterrakey_domain::PublicPulse {
            architect_version: digitalterrakey_domain::ARCHITECT_VERSION.to_string(),
            spec_sha256: "a".repeat(64),
            tick_unix_sec: 1_796_600_042,
            prev_pulse_hash: "0".repeat(64),
            buoys_merkle_root: "1".repeat(64),
            tide_batch_hash: "2".repeat(64),
            pulse_hash: "3".repeat(64),
            canonical_bytes_hex: "aa".repeat(32),
            signature_hex: "bb".repeat(64),
            health_status: digitalterrakey_domain::EntropyHealth::Healthy,
            tide_count: 5,
            bio_count: 1,
            maritime_count: 1,
        }
    }

    fn sample_catalog() -> digitalterrakey_domain::SignedCatalogManifest {
        digitalterrakey_domain::SignedCatalogManifest {
            catalog_cid_blake3: "c".repeat(64),
            signature_hex: "d".repeat(128),
            payload: digitalterrakey_domain::CatalogPayload {
                catalog_version: digitalterrakey_domain::DTK_CATALOG_VERSION.to_string(),
                schema_migration_version: 1,
                genesis: sample_genesis(),
                buoys: vec![],
                lighthouses: vec![],
                fish_species: vec![],
                fish_schools: vec![],
                ecosystems: vec![],
                basins: vec![],
                sensors: vec![],
            },
        }
    }

    fn sample_envelope() -> digitalterrakey_domain::StreamDeltaEnvelope {
        digitalterrakey_domain::StreamDeltaEnvelope {
            stream_schema: digitalterrakey_domain::DTK_STREAM_SCHEMA_VERSION.to_string(),
            world_id: digitalterrakey_domain::DEFAULT_WORLD_ID.to_string(),
            genesis_unix_sec: 1_796_600_000,
            existence_seq: 42,
            elapsed_since_genesis_sec: 42,
            health_status: digitalterrakey_domain::EntropyHealth::Healthy,
            pulse: sample_pulse(),
            delta: digitalterrakey_domain::StreamDeltaPayload {
                active_buoys_count: 10,
                active_basins_count: 1,
                active_fish_count: 1,
                traveling_fragments: vec![],
                active_school_delta: vec![],
                basins_merkle_root: "4".repeat(64),
                active_basins: vec![],
            },
        }
    }

    impl DtkMcpBackend for MockMcpBackend {
        fn is_read_only_relay(&self) -> bool {
            self.read_only_relay
        }

        fn is_relay_synced(&self) -> BoxFuture<'_, bool> {
            let synced = self.relay_synced;
            Box::pin(async move { synced })
        }

        fn push_basin_pulse(
            &self,
            _ctx: McpCallerContext,
            req: McpPushPulseInput,
        ) -> BoxFuture<'_, Result<McpPushPulseResult, McpBackendError>> {
            Box::pin(async move {
                if self.read_only_relay {
                    return Err(McpBackendError::ForbiddenReadOnly(
                        "relay node is read-only".into(),
                    ));
                }
                let (digest, fragment, _) = req.compute_digest_and_fragment(1_796_600_042_000);
                Ok(McpPushPulseResult {
                    accepted: true,
                    basin_id: req.basin_id,
                    queue_lane: "public_mcp".into(),
                    extracted_fragment: fragment,
                    leaf_hash_hex: hex::encode(digest),
                    coarse_geo: None,
                })
            })
        }

        fn push_facecheck_pulse(
            &self,
            _ctx: McpCallerContext,
            _raw_pulse_json: Value,
        ) -> BoxFuture<'_, Result<digitalterrakey_domain::SignedBioSnapshotReceipt, McpBackendError>>
        {
            Box::pin(async move {
                if self.read_only_relay {
                    return Err(McpBackendError::ForbiddenReadOnly(
                        "relay node is read-only".into(),
                    ));
                }
                Ok(digitalterrakey_domain::SignedBioSnapshotReceipt {
                    receipt: digitalterrakey_domain::BioSnapshotReceipt {
                        receipt_id: "rcpt-1".into(),
                        fish_id: "a".repeat(64),
                        event_kind: digitalterrakey_domain::FaceCheckEventKind::Birth,
                        identity_tier: digitalterrakey_domain::IdentityTier::KycIdVerified,
                        extracted_fragment: digitalterrakey_domain::TwoCharFragment::new('4', 'c')
                            .unwrap(),
                        tick_unix_sec: 1_796_600_042,
                        pulse_hash: "3".repeat(64),
                        occurred_at_ms: 1_796_600_042_000,
                    },
                    beacon_pubkey_hex: "b".repeat(64),
                    receipt_hash_hex: "c".repeat(64),
                    signature_hex: "d".repeat(128),
                })
            })
        }

        fn register_basin(
            &self,
            _ctx: McpCallerContext,
            req: digitalterrakey_domain::BasinRegistrationRequest,
        ) -> BoxFuture<'_, Result<digitalterrakey_domain::BasinRegistrationResult, McpBackendError>>
        {
            Box::pin(async move {
                if self.read_only_relay {
                    return Err(McpBackendError::ForbiddenReadOnly(
                        "relay node is read-only".into(),
                    ));
                }
                Ok(digitalterrakey_domain::BasinRegistrationResult {
                    basin: digitalterrakey_domain::StreamBasinSpec {
                        basin_id: req.basin_id,
                        display_name: req.display_name,
                        kind: req.kind,
                        expected_hz: req.expected_hz,
                        approx_lat: req.approx_lat,
                        approx_lon: req.approx_lon,
                        approx_country: req.approx_country,
                    },
                    stream_token: "dtk_stream_mock_token".into(),
                    key_id: "key-mock-1".into(),
                    beacon_pubkey_hex: "b".repeat(64),
                })
            })
        }

        fn get_earth_key_pulse(&self) -> BoxFuture<'_, Result<McpEarthKeyPulse, McpBackendError>> {
            Box::pin(async move {
                if self.read_only_relay && !self.relay_synced {
                    return Err(McpBackendError::NotSynced("relay not synced".into()));
                }
                Ok(McpEarthKeyPulse {
                    world_id: digitalterrakey_domain::DEFAULT_WORLD_ID.to_string(),
                    existence_seq: 42,
                    genesis_unix_sec: 1_796_600_000,
                    elapsed_since_genesis_sec: 42,
                    health_status: digitalterrakey_domain::EntropyHealth::Healthy,
                    pulse: sample_pulse(),
                    basins_merkle_root: "4".repeat(64),
                })
            })
        }

        fn get_catalog_and_live_state(
            &self,
        ) -> BoxFuture<'_, Result<McpCatalogAndLiveState, McpBackendError>> {
            Box::pin(async move {
                if self.read_only_relay && !self.relay_synced {
                    return Err(McpBackendError::NotSynced("relay not synced".into()));
                }
                Ok(McpCatalogAndLiveState {
                    catalog: sample_catalog(),
                    live_snapshot: Some(sample_envelope()),
                })
            })
        }

        fn read_resource(&self, uri: &str) -> BoxFuture<'_, Result<Value, McpBackendError>> {
            let uri = uri.to_string();
            Box::pin(async move {
                if self.read_only_relay && !self.relay_synced {
                    return Err(McpBackendError::NotSynced("relay not synced".into()));
                }
                match uri.as_str() {
                    "dtk://genesis" => Ok(serde_json::to_value(sample_genesis()).unwrap()),
                    "dtk://catalog/v1" => Ok(serde_json::to_value(sample_catalog()).unwrap()),
                    "dtk://pulse/latest" => Ok(serde_json::to_value(sample_pulse()).unwrap()),
                    "dtk://basins/live" => Ok(json!({ "active_basins": [] })),
                    "dtk://school/active" => Ok(json!({ "active_school": [] })),
                    _ => Err(McpBackendError::NotFound(format!("unknown resource: {uri}"))),
                }
            })
        }

        fn subscribe_stream_deltas(
            &self,
        ) -> broadcast::Receiver<digitalterrakey_domain::StreamDeltaEnvelope> {
            self.delta_tx.subscribe()
        }
    }

    #[tokio::test]
    async fn initialize_ping_tools_list_and_resources_list_match_mcp_2025_03_26() {
        let app = mcp_router(Arc::new(MockMcpBackend::new(false, true)));

        let init_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/mcp")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "jsonrpc": "2.0",
                            "id": 1,
                            "method": "initialize",
                            "params": { "protocolVersion": MCP_PROTOCOL_VERSION }
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(init_resp.status(), StatusCode::OK);
        let init_json: Value = serde_json::from_slice(
            &axum::body::to_bytes(init_resp.into_body(), 64 * 1024)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(init_json["result"]["protocolVersion"], MCP_PROTOCOL_VERSION);

        let notif_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/mcp")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "jsonrpc": "2.0",
                            "method": "notifications/initialized"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(notif_resp.status(), StatusCode::ACCEPTED);

        let ping_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/mcp")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({ "jsonrpc": "2.0", "id": 2, "method": "ping" }).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ping_resp.status(), StatusCode::OK);
        let ping_json: Value = serde_json::from_slice(
            &axum::body::to_bytes(ping_resp.into_body(), 64 * 1024)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(ping_json["id"], 2);
        assert!(ping_json["result"].is_object());

        let tools_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/mcp")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/list" }).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let tools_json: Value = serde_json::from_slice(
            &axum::body::to_bytes(tools_resp.into_body(), 64 * 1024)
                .await
                .unwrap(),
        )
        .unwrap();
        let tool_names: Vec<&str> = tools_json["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap())
            .collect();
        assert_eq!(
            tool_names,
            vec![
                "dtk_push_pulse",
                "dtk_push_facecheck_pulse",
                "dtk_register_basin",
                "dtk_get_earth_key_pulse",
                "dtk_get_catalog_and_live_state",
            ]
        );

        let res_resp = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/mcp")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({ "jsonrpc": "2.0", "id": 4, "method": "resources/list" })
                            .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let res_json: Value = serde_json::from_slice(
            &axum::body::to_bytes(res_resp.into_body(), 64 * 1024)
                .await
                .unwrap(),
        )
        .unwrap();
        let res_uris: Vec<&str> = res_json["result"]["resources"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["uri"].as_str().unwrap())
            .collect();
        assert_eq!(
            res_uris,
            vec![
                "dtk://genesis",
                "dtk://catalog/v1",
                "dtk://pulse/latest",
                "dtk://basins/live",
                "dtk://school/active",
            ]
        );
    }

    #[tokio::test]
    async fn tools_call_and_resources_read_dispatch_and_map_relay_read_only_error_code() {
        let relay_app = mcp_router(Arc::new(MockMcpBackend::new(true, true)));

        for (id, tool_name, args) in [
            (
                10,
                "dtk_push_pulse",
                json!({ "basin_id": "river:public-global", "payload": "sample" }),
            ),
            (
                11,
                "dtk_push_facecheck_pulse",
                json!({
                    "fish_id": "a".repeat(64),
                    "event_kind": "birth",
                    "event_hash": "evt1",
                    "occurred_at_ms": 1796600042000_i64
                }),
            ),
            (
                12,
                "dtk_register_basin",
                json!({
                    "basin_id": "lake:test",
                    "display_name": "Test Lake",
                    "kind": "lake",
                    "expected_hz": 1.0
                }),
            ),
        ] {
            let resp = relay_app
                .clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri("/mcp")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({
                                "jsonrpc": "2.0",
                                "id": id,
                                "method": "tools/call",
                                "params": { "name": tool_name, "arguments": args }
                            })
                            .to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(resp.status(), StatusCode::OK);
            let body: Value = serde_json::from_slice(
                &axum::body::to_bytes(resp.into_body(), 64 * 1024)
                    .await
                    .unwrap(),
            )
            .unwrap();
            assert_eq!(body["error"]["code"], -32003);
        }

        let read_tool_resp = relay_app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/mcp")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "jsonrpc": "2.0",
                            "id": 13,
                            "method": "tools/call",
                            "params": { "name": "dtk_get_earth_key_pulse", "arguments": {} }
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let read_tool_json: Value = serde_json::from_slice(
            &axum::body::to_bytes(read_tool_resp.into_body(), 64 * 1024)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(read_tool_json["result"]["isError"], false);
        assert_eq!(
            read_tool_json["result"]["structuredContent"]["existence_seq"],
            42
        );

        let res_read_resp = relay_app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/mcp")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "jsonrpc": "2.0",
                            "id": 14,
                            "method": "resources/read",
                            "params": { "uri": "dtk://genesis" }
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let res_read_json: Value = serde_json::from_slice(
            &axum::body::to_bytes(res_read_resp.into_body(), 64 * 1024)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            res_read_json["result"]["contents"][0]["uri"],
            "dtk://genesis"
        );
        assert_eq!(
            res_read_json["result"]["contents"][0]["mimeType"],
            "application/json"
        );
    }

    #[tokio::test]
    async fn mcp_sse_stream_emits_catalog_sync_followed_by_tick_delta() {
        let backend = Arc::new(MockMcpBackend::new(false, true));
        let app = mcp_router(backend.clone());

        let resp = app
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/mcp")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let content_type = resp
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        assert!(content_type.starts_with("text/event-stream"));

        let mut stream = resp.into_body().into_data_stream();
        let first_chunk = stream.next().await.unwrap().unwrap();
        let first_text = String::from_utf8_lossy(&first_chunk);
        assert!(
            first_text.contains("event: catalog_sync"),
            "expected catalog_sync event, got: {first_text}"
        );

        backend.delta_tx.send(sample_envelope()).unwrap();
        let second_chunk = stream.next().await.unwrap().unwrap();
        let second_text = String::from_utf8_lossy(&second_chunk);
        assert!(
            second_text.contains("event: tick_delta"),
            "expected tick_delta event, got: {second_text}"
        );
        assert!(second_text.contains("DTK_STREAM:v1.0.0"));
    }

    #[tokio::test]
    async fn jsonrpc_error_codes_parse_errors_and_notifications_conform_to_spec() {
        let app = mcp_router(Arc::new(MockMcpBackend::new(false, true)));

        // Invalid JSON -> -32700 Parse error
        let bad_json = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/mcp")
                    .header("content-type", "application/json")
                    .body(Body::from("{not valid json"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(bad_json.status(), StatusCode::OK);
        let bad_json_val: Value = serde_json::from_slice(
            &axum::body::to_bytes(bad_json.into_body(), 64 * 1024)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(bad_json_val["error"]["code"], -32700);

        // Unknown method -> -32601 Method not found
        let unknown_method = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/mcp")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({ "jsonrpc": "2.0", "id": 7, "method": "tools/unknown" })
                            .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let unknown_method_val: Value = serde_json::from_slice(
            &axum::body::to_bytes(unknown_method.into_body(), 64 * 1024)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(unknown_method_val["error"]["code"], -32601);

        // Request without id -> 202 Accepted empty body
        let notif = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/mcp")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({ "jsonrpc": "2.0", "method": "notifications/cancelled" })
                            .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(notif.status(), StatusCode::ACCEPTED);
        assert!(axum::body::to_bytes(notif.into_body(), 64 * 1024)
            .await
            .unwrap()
            .is_empty());

        // Unknown resource -> -32004
        let unknown_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/mcp")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "jsonrpc": "2.0",
                            "id": 8,
                            "method": "resources/read",
                            "params": { "uri": "dtk://does-not-exist" }
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let unknown_res_val: Value = serde_json::from_slice(
            &axum::body::to_bytes(unknown_res.into_body(), 64 * 1024)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(unknown_res_val["error"]["code"], -32004);

        // Verify all 10 McpBackendError -> JSON-RPC error code mappings
        let expected_codes = [
            (McpBackendError::ForbiddenReadOnly("x".into()), -32003),
            (McpBackendError::RateLimited("x".into()), -32029),
            (McpBackendError::Unauthorized("x".into()), -32001),
            (McpBackendError::NotSynced("x".into()), -32053),
            (McpBackendError::QueueFull("x".into()), -32054),
            (McpBackendError::ReplayDetected("x".into()), -32009),
            (McpBackendError::PrivacyViolation("x".into()), -32022),
            (McpBackendError::NotFound("x".into()), -32004),
            (McpBackendError::InvalidParams("x".into()), -32602),
            (McpBackendError::Internal("x".into()), -32603),
        ];
        for (err, expected_code) in expected_codes {
            let (code, _, _) = map_backend_error(&err);
            assert_eq!(code, expected_code);
        }
    }

    #[tokio::test]
    async fn primary_tools_succeed_and_unsynced_relay_sse_returns_503_and_handles_lag_close() {
        let primary_app = mcp_router(Arc::new(MockMcpBackend::new(false, true)));
        for (id, tool_name, args) in [
            (
                20,
                "dtk_push_pulse",
                json!({ "basin_id": "river:public-global", "payload": "wave-entropy" }),
            ),
            (
                21,
                "dtk_push_facecheck_pulse",
                json!({
                    "fish_id": "a".repeat(64),
                    "event_kind": "birth",
                    "event_hash": "evt1",
                    "occurred_at_ms": 1796600042000_i64
                }),
            ),
            (
                22,
                "dtk_register_basin",
                json!({
                    "basin_id": "lake:chapala",
                    "display_name": "Lago de Chapala",
                    "kind": "lake",
                    "expected_hz": 1.0
                }),
            ),
            (23, "dtk_get_catalog_and_live_state", json!({})),
        ] {
            let resp = primary_app
                .clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri("/mcp")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({
                                "jsonrpc": "2.0",
                                "id": id,
                                "method": "tools/call",
                                "params": { "name": tool_name, "arguments": args }
                            })
                            .to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(resp.status(), StatusCode::OK);
            let body: Value = serde_json::from_slice(
                &axum::body::to_bytes(resp.into_body(), 64 * 1024)
                    .await
                    .unwrap(),
            )
            .unwrap();
            assert_eq!(body["result"]["isError"], false);
            assert_eq!(body["result"]["content"][0]["type"], "text");
            assert!(body["result"]["structuredContent"].is_object());
        }

        // Unsynced relay SSE returns 503
        let unsynced_relay = mcp_router(Arc::new(MockMcpBackend::new(true, false)));
        let sse_503 = unsynced_relay
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/mcp")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(sse_503.status(), StatusCode::SERVICE_UNAVAILABLE);

        // Lagged + closed broadcast channel continues gracefully and terminates cleanly
        let backend = Arc::new(MockMcpBackend::new(false, true));
        let app = mcp_router(backend.clone());
        let resp = app
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/mcp")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let mut stream = resp.into_body().into_data_stream();
        let first = stream.next().await.unwrap().unwrap();
        assert!(String::from_utf8_lossy(&first).contains("event: catalog_sync"));

        // Overflow channel (capacity 16) to force RecvError::Lagged on subscriber
        for _ in 0..24 {
            let _ = backend.delta_tx.send(sample_envelope());
        }
        let lagged_next = stream.next().await.unwrap().unwrap();
        assert!(String::from_utf8_lossy(&lagged_next).contains("event: tick_delta"));

        drop(backend);
        while let Some(item) = stream.next().await {
            assert!(item.is_ok());
        }
    }

    #[test]
    fn caller_context_extracts_headers_and_redacts_secrets_in_debug() {
        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, "Bearer dtk_stream_secret_xyz".parse().unwrap());
        headers.insert("x-api-key", "api-secret-key".parse().unwrap());
        headers.insert("x-facecheck-key-id", "fc-1".parse().unwrap());
        headers.insert("x-facecheck-timestamp", "1796600042".parse().unwrap());
        headers.insert("x-facecheck-signature", "sig-secret".parse().unwrap());

        let ctx = McpCallerContext::from_headers(&headers);
        assert_eq!(ctx.bearer_token.as_deref(), Some("dtk_stream_secret_xyz"));
        assert_eq!(ctx.api_key.as_deref(), Some("api-secret-key"));
        assert_eq!(ctx.fc_key_id.as_deref(), Some("fc-1"));
        assert_eq!(ctx.fc_timestamp, Some(1_796_600_042));
        assert_eq!(ctx.fc_signature.as_deref(), Some("sig-secret"));

        let dbg = format!("{ctx:?}");
        assert!(!dbg.contains("dtk_stream_secret_xyz"));
        assert!(!dbg.contains("api-secret-key"));
        assert!(!dbg.contains("sig-secret"));
    }

    #[test]
    fn facecheck_coarse_region_schema_matches_domain_struct() {
        let defs = tool_definitions();
        let fc_tool = defs
            .iter()
            .find(|t| t.name == TOOL_PUSH_FACECHECK_PULSE)
            .expect("facecheck tool defined");
        let region_schema = &fc_tool.input_schema["properties"]["coarse_region"];
        let mut prop_keys: Vec<&str> = region_schema["properties"]
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        prop_keys.sort_unstable();
        assert_eq!(prop_keys, vec!["lat", "lon", "precision_km"]);
        assert_eq!(region_schema["additionalProperties"], false);

        let valid_pulse = json!({
            "fish_id": "a".repeat(64),
            "event_kind": "birth",
            "event_hash": "evt-1",
            "coarse_region": { "lat": 20.7, "lon": -103.3, "precision_km": 11.1 },
            "occurred_at_ms": 1_796_600_042_000_i64
        });
        assert!(serde_json::from_value::<digitalterrakey_domain::FaceCheckPulse>(valid_pulse).is_ok());

        let rejected_city_pulse = json!({
            "fish_id": "a".repeat(64),
            "event_kind": "birth",
            "event_hash": "evt-2",
            "coarse_region": { "city": "Guadalajara", "lat": 20.7, "lon": -103.3, "precision_km": 11.1 },
            "occurred_at_ms": 1_796_600_042_000_i64
        });
        assert!(
            serde_json::from_value::<digitalterrakey_domain::FaceCheckPulse>(rejected_city_pulse)
                .is_err()
        );
    }

    #[test]
    fn push_pulse_input_redacts_payload_and_stream_token_in_debug() {
        let input = McpPushPulseInput {
            basin_id: "lake:chapala".into(),
            payload_digest_hex: Some("ab".repeat(32)),
            payload: Some("sensitive-raw-payload-secret".into()),
            occurred_at_ms: Some(1_796_600_042_000),
            stream_token: Some("dtk_stream_super_secret_token".into()),
        };
        let dbg = format!("{input:?}");
        assert!(!dbg.contains("sensitive-raw-payload-secret"));
        assert!(!dbg.contains("dtk_stream_super_secret_token"));
        assert!(dbg.contains("has_payload: true"));
        assert!(dbg.contains("has_stream_token: true"));
    }

    #[test]
    fn push_pulse_input_validates_clock_skew_against_server_now_ms() {
        let server_now_ms = 1_796_629_200_000_i64;
        for bad_ts in [
            i64::MAX,
            i64::MIN,
            -1,
            server_now_ms + 60_001,
            server_now_ms - 60_001,
        ] {
            let input = McpPushPulseInput {
                basin_id: "river:public-global".into(),
                payload_digest_hex: None,
                payload: Some("skewed".into()),
                occurred_at_ms: Some(bad_ts),
                stream_token: None,
            };
            let err = input
                .compute_validated_digest_and_fragment(server_now_ms)
                .unwrap_err();
            assert_eq!(
                err,
                McpBackendError::InvalidParams(
                    "occurred_at_ms exceeds +-60s clock skew tolerance".to_string()
                )
            );
        }

        let valid = McpPushPulseInput {
            basin_id: "river:public-global".into(),
            payload_digest_hex: None,
            payload: Some("ok".into()),
            occurred_at_ms: Some(server_now_ms + 60_000),
            stream_token: None,
        };
        let (_, _, effective) = valid
            .compute_validated_digest_and_fragment(server_now_ms)
            .unwrap();
        assert_eq!(effective, server_now_ms + 60_000);
    }
}
