use crate::McpBackendError;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const MCP_PROTOCOL_VERSION: &str = "2025-03-26";
pub const MCP_SERVER_NAME: &str = "digitalterrakey-mcp";
pub const MCP_SERVER_VERSION: &str = env!("CARGO_PKG_VERSION");

pub const RESOURCE_GENESIS: &str = "dtk://genesis";
pub const RESOURCE_CATALOG_V1: &str = "dtk://catalog/v1";
pub const RESOURCE_PULSE_LATEST: &str = "dtk://pulse/latest";
pub const RESOURCE_BASINS_LIVE: &str = "dtk://basins/live";
pub const RESOURCE_SCHOOL_ACTIVE: &str = "dtk://school/active";

pub const TOOL_PUSH_PULSE: &str = "dtk_push_pulse";
pub const TOOL_PUSH_FACECHECK_PULSE: &str = "dtk_push_facecheck_pulse";
pub const TOOL_REGISTER_BASIN: &str = "dtk_register_basin";
pub const TOOL_GET_EARTH_KEY_PULSE: &str = "dtk_get_earth_key_pulse";
pub const TOOL_GET_CATALOG_AND_LIVE_STATE: &str = "dtk_get_catalog_and_live_state";

pub const JSONRPC_PARSE_ERROR: i64 = -32700;
pub const JSONRPC_INVALID_REQUEST: i64 = -32600;
pub const JSONRPC_METHOD_NOT_FOUND: i64 = -32601;
pub const JSONRPC_INVALID_PARAMS: i64 = -32602;
pub const JSONRPC_INTERNAL_ERROR: i64 = -32603;

pub const MCP_ERR_UNAUTHORIZED: i64 = -32001;
pub const MCP_ERR_RELAY_READ_ONLY: i64 = -32003;
pub const MCP_ERR_NOT_FOUND: i64 = -32004;
pub const MCP_ERR_REPLAY_DETECTED: i64 = -32009;
pub const MCP_ERR_PRIVACY_VIOLATION: i64 = -32022;
pub const MCP_ERR_RATE_LIMITED: i64 = -32029;
pub const MCP_ERR_RELAY_NOT_SYNCED: i64 = -32053;
pub const MCP_ERR_INGEST_QUEUE_FULL: i64 = -32054;

#[derive(Debug, Clone, Deserialize)]
pub struct JsonRpcRequest {
    pub jsonrpc: String,
    #[serde(default)]
    pub id: Option<Value>,
    pub method: String,
    #[serde(default)]
    pub params: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct JsonRpcErrorObject {
    pub code: i64,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct JsonRpcResponse {
    pub jsonrpc: String,
    pub id: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<JsonRpcErrorObject>,
}

impl JsonRpcResponse {
    pub fn ok(id: Value, result: Value) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(result),
            error: None,
        }
    }

    pub fn err(
        id: Value,
        code: i64,
        message: impl Into<String>,
        data: Option<Value>,
    ) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id,
            result: None,
            error: Some(JsonRpcErrorObject {
                code,
                message: message.into(),
                data,
            }),
        }
    }

    pub fn from_backend_error(id: Value, err: &McpBackendError) -> Self {
        let (code, kind, detail) = map_backend_error(err);
        Self::err(
            id,
            code,
            format!("{kind}: {detail}"),
            Some(json!({ "kind": kind })),
        )
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct CallToolParams {
    pub name: String,
    #[serde(default)]
    pub arguments: Option<Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReadResourceParams {
    pub uri: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ToolTextContent {
    #[serde(rename = "type")]
    pub kind: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CallToolResult {
    pub content: Vec<ToolTextContent>,
    pub structured_content: Value,
    pub is_error: bool,
}

impl CallToolResult {
    pub fn success(value: Value) -> Self {
        let text = serde_json::to_string_pretty(&value).unwrap_or_else(|_| value.to_string());
        Self {
            content: vec![ToolTextContent {
                kind: "text".to_string(),
                text,
            }],
            structured_content: value,
            is_error: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ResourceContentItem {
    pub uri: String,
    pub mime_type: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReadResourceResult {
    pub contents: Vec<ResourceContentItem>,
}

impl ReadResourceResult {
    pub fn json(uri: impl Into<String>, value: &Value) -> Self {
        let text = serde_json::to_string(value).unwrap_or_else(|_| "null".to_string());
        Self {
            contents: vec![ResourceContentItem {
                uri: uri.into(),
                mime_type: "application/json".to_string(),
                text,
            }],
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpToolAnnotations {
    pub read_only_hint: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpToolDefinition {
    pub name: &'static str,
    pub description: &'static str,
    pub input_schema: Value,
    pub annotations: McpToolAnnotations,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpResourceDefinition {
    pub uri: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub mime_type: &'static str,
}

pub fn initialize_result_json() -> Value {
    json!({
        "protocolVersion": MCP_PROTOCOL_VERSION,
        "capabilities": {
            "tools": { "listChanged": false },
            "resources": { "subscribe": false, "listChanged": false }
        },
        "serverInfo": {
            "name": MCP_SERVER_NAME,
            "version": MCP_SERVER_VERSION
        },
        "instructions": "DigitalTerraKey public MCP server (ARCHITECT:v1.0.0, DTK_CATALOG:v1.0.0). Read state via dtk:// resources or stream 1Hz updates via GET /mcp SSE."
    })
}

pub fn tool_definitions() -> Vec<McpToolDefinition> {
    vec![
        McpToolDefinition {
            name: TOOL_PUSH_PULSE,
            description: "Push an ephemeral entropy pulse to river:public-global (RAM rate-limited) or an authenticated River/Lake basin with a dtk_stream_* token. Hash-and-discard in RAM with coarse MMDB city quantization.",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "basin_id": {
                        "type": "string",
                        "default": "river:public-global",
                        "description": "Target basin ID (defaults to river:public-global)"
                    },
                    "payload_digest_hex": {
                        "type": "string",
                        "description": "Optional hex digest of ephemeral client payload"
                    },
                    "payload": {
                        "type": "string",
                        "description": "Optional ephemeral payload string (hashed and immediately discarded)"
                    },
                    "occurred_at_ms": {
                        "type": "integer",
                        "description": "Optional client observation timestamp in Unix milliseconds"
                    },
                    "stream_token": {
                        "type": "string",
                        "description": "Optional dtk_stream_* bearer token when not supplied in Authorization header"
                    }
                },
                "additionalProperties": false
            }),
            annotations: McpToolAnnotations {
                read_only_hint: false,
            },
        },
        McpToolDefinition {
            name: TOOL_PUSH_FACECHECK_PULSE,
            description: "Submit an HMAC-SHA256 authenticated FaceCheck biometric lifecycle event (birth, heartbeat, consume, pulse_end) with zero PII and receive an Ed25519 SignedBioSnapshotReceipt.",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "fish_id": { "type": "string", "description": "Pseudonymized 64-char lowercase hex fish_id" },
                    "event_kind": { "type": "string", "enum": ["birth", "heartbeat", "consume", "pulse_end"] },
                    "identity_tier": { "type": "string", "enum": ["unverified", "biometric_only", "kyc_id_verified"] },
                    "is_master": { "type": "boolean" },
                    "consumed_fish_id": { "type": ["string", "null"] },
                    "peer_is_master": { "type": ["boolean", "null"] },
                    "peer_born_at_ms": { "type": ["integer", "null"] },
                    "event_hash": { "type": "string" },
                    "coarse_region": {
                        "type": ["object", "null"],
                        "properties": {
                            "city": { "type": ["string", "null"] },
                            "country": { "type": ["string", "null"] },
                            "lat": { "type": "number" },
                            "lon": { "type": "number" },
                            "precision_km": { "type": "number" }
                        },
                        "required": ["lat", "lon", "precision_km"],
                        "additionalProperties": false
                    },
                    "occurred_at_ms": { "type": "integer" }
                },
                "required": ["fish_id", "event_kind", "event_hash", "occurred_at_ms"],
                "additionalProperties": false
            }),
            annotations: McpToolAnnotations {
                read_only_hint: false,
            },
        },
        McpToolDefinition {
            name: TOOL_REGISTER_BASIN,
            description: "Register a structural River or Lake basin in catalog_basins and mint a stateless Ed25519 dtk_stream_* token.",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "basin_id": { "type": "string" },
                    "display_name": { "type": "string" },
                    "kind": { "type": "string", "enum": ["river", "lake"] },
                    "expected_hz": { "type": "number" },
                    "approx_city": { "type": ["string", "null"] },
                    "approx_country": { "type": ["string", "null"] },
                    "approx_lat": { "type": ["number", "null"] },
                    "approx_lon": { "type": ["number", "null"] }
                },
                "required": ["basin_id", "display_name", "kind", "expected_hz"],
                "additionalProperties": false
            }),
            annotations: McpToolAnnotations {
                read_only_hint: false,
            },
        },
        McpToolDefinition {
            name: TOOL_GET_EARTH_KEY_PULSE,
            description: "Return the latest signed Earth Key public pulse, genesis clock (Day 0 / Second 0), existence_seq, and basins_merkle_root.",
            input_schema: json!({
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }),
            annotations: McpToolAnnotations {
                read_only_hint: true,
            },
        },
        McpToolDefinition {
            name: TOOL_GET_CATALOG_AND_LIVE_STATE,
            description: "Return the signed structural catalog (DTK_CATALOG:v1.0.0) and the latest live RAM stream snapshot (buoys, basins, and active school).",
            input_schema: json!({
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }),
            annotations: McpToolAnnotations {
                read_only_hint: true,
            },
        },
    ]
}

pub fn resource_definitions() -> Vec<McpResourceDefinition> {
    vec![
        McpResourceDefinition {
            uri: RESOURCE_GENESIS,
            name: "world_genesis",
            description: "Immutable WorldGenesis anchor (world_id, genesis_unix_sec, beacon_pubkey_hex, existence_seq)",
            mime_type: "application/json",
        },
        McpResourceDefinition {
            uri: RESOURCE_CATALOG_V1,
            name: "catalog_v1",
            description: "Signed structural catalog manifest (DTK_CATALOG:v1.0.0)",
            mime_type: "application/json",
        },
        McpResourceDefinition {
            uri: RESOURCE_PULSE_LATEST,
            name: "latest_pulse",
            description: "Latest Ed25519-signed Earth Key PublicPulse",
            mime_type: "application/json",
        },
        McpResourceDefinition {
            uri: RESOURCE_BASINS_LIVE,
            name: "live_basins",
            description: "Active River and Lake basins with observed_hz, leaf hashes, and basins_merkle_root",
            mime_type: "application/json",
        },
        McpResourceDefinition {
            uri: RESOURCE_SCHOOL_ACTIVE,
            name: "active_school",
            description: "Live active Fish school telemetry (ACTIVE/FADING/FLATLINE, ECG amplitude, coarse positions)",
            mime_type: "application/json",
        },
    ]
}

pub fn is_known_resource_uri(uri: &str) -> bool {
    matches!(
        uri,
        RESOURCE_GENESIS
            | RESOURCE_CATALOG_V1
            | RESOURCE_PULSE_LATEST
            | RESOURCE_BASINS_LIVE
            | RESOURCE_SCHOOL_ACTIVE
    )
}

pub fn map_backend_error(err: &McpBackendError) -> (i64, &'static str, String) {
    match err {
        McpBackendError::ForbiddenReadOnly(msg) => {
            (MCP_ERR_RELAY_READ_ONLY, "RELAY_READ_ONLY", msg.clone())
        }
        McpBackendError::RateLimited(msg) => (MCP_ERR_RATE_LIMITED, "RATE_LIMITED", msg.clone()),
        McpBackendError::Unauthorized(msg) => (MCP_ERR_UNAUTHORIZED, "UNAUTHORIZED", msg.clone()),
        McpBackendError::NotSynced(msg) => (MCP_ERR_RELAY_NOT_SYNCED, "RELAY_NOT_SYNCED", msg.clone()),
        McpBackendError::QueueFull(msg) => {
            (MCP_ERR_INGEST_QUEUE_FULL, "INGEST_QUEUE_FULL", msg.clone())
        }
        McpBackendError::ReplayDetected(msg) => {
            (MCP_ERR_REPLAY_DETECTED, "REPLAY_DETECTED", msg.clone())
        }
        McpBackendError::PrivacyViolation(msg) => (
            MCP_ERR_PRIVACY_VIOLATION,
            "PRIVACY_POLICY_VIOLATION",
            msg.clone(),
        ),
        McpBackendError::NotFound(msg) => (MCP_ERR_NOT_FOUND, "NOT_FOUND", msg.clone()),
        McpBackendError::InvalidParams(msg) => (JSONRPC_INVALID_PARAMS, "INVALID_PARAMS", msg.clone()),
        McpBackendError::Internal(msg) => (JSONRPC_INTERNAL_ERROR, "INTERNAL_ERROR", msg.clone()),
    }
}
