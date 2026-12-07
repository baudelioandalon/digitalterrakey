use crate::protocol::{
    initialize_result_json, is_known_resource_uri, resource_definitions, tool_definitions,
    CallToolParams, CallToolResult, JsonRpcRequest, JsonRpcResponse, ReadResourceParams,
    ReadResourceResult, JSONRPC_INVALID_PARAMS, JSONRPC_INVALID_REQUEST, JSONRPC_METHOD_NOT_FOUND,
    JSONRPC_PARSE_ERROR, TOOL_GET_CATALOG_AND_LIVE_STATE, TOOL_GET_EARTH_KEY_PULSE,
    TOOL_PUSH_FACECHECK_PULSE, TOOL_PUSH_PULSE, TOOL_REGISTER_BASIN,
};
use crate::{DtkMcpBackend, McpBackendError, McpCallerContext, McpPushPulseInput};
use axum::body::Bytes;
use axum::extract::{Extension, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use digitalterrakey_domain::BasinRegistrationRequest;
use futures_util::stream::{self, StreamExt};
use serde_json::{json, Value};
use std::convert::Infallible;
use std::future::ready;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::broadcast;

/// Builds a standalone Axum router mounting `POST /mcp` and `GET /mcp` (SSE).
pub fn mcp_router<B: DtkMcpBackend>(backend: Arc<B>) -> Router {
    Router::new()
        .route("/mcp", post(handle_mcp_post::<B>).get(handle_mcp_get_sse::<B>))
        .with_state(backend)
}

/// Standalone Axum handler for `POST /mcp`.
///
/// Uses an upstream `Extension<McpCallerContext>` if present (for example when
/// `digitalterrakey-server` injects `ip_window_hash` and `coarse_geo` from
/// `ConnectInfo<SocketAddr>` + `OfflineMmdbLocator`); otherwise extracts auth
/// headers directly into `McpCallerContext`.
pub async fn handle_mcp_post<B: DtkMcpBackend>(
    State(backend): State<Arc<B>>,
    headers: HeaderMap,
    maybe_ctx: Option<Extension<McpCallerContext>>,
    body: Bytes,
) -> Response {
    let ctx = match maybe_ctx {
        Some(Extension(ctx)) => ctx,
        None => McpCallerContext::from_headers(&headers),
    };
    handle_mcp_post_with_context(backend.as_ref(), ctx, &body).await
}

/// Executes a JSON-RPC 2.0 MCP request with an explicit `McpCallerContext`
/// and maps notifications to HTTP `202 Accepted` (empty body) per MCP `2025-03-26`.
pub async fn handle_mcp_post_with_context<B: DtkMcpBackend>(
    backend: &B,
    ctx: McpCallerContext,
    req_bytes: &[u8],
) -> Response {
    match process_jsonrpc_request(backend, ctx, req_bytes).await {
        Some(resp) => (StatusCode::OK, Json(resp)).into_response(),
        None => StatusCode::ACCEPTED.into_response(),
    }
}

/// Processes raw JSON-RPC 2.0 request bytes against a `DtkMcpBackend`.
///
/// Returns `None` for JSON-RPC notifications (no `"id"` or
/// `"notifications/initialized"`), which HTTP transport converts to `202 Accepted`.
pub async fn process_jsonrpc_request<B: DtkMcpBackend>(
    backend: &B,
    ctx: McpCallerContext,
    req_bytes: &[u8],
) -> Option<JsonRpcResponse> {
    let req: JsonRpcRequest = match serde_json::from_slice(req_bytes) {
        Ok(req) => req,
        Err(err) => {
            return Some(JsonRpcResponse::err(
                Value::Null,
                JSONRPC_PARSE_ERROR,
                format!("Parse error: {err}"),
                None,
            ));
        }
    };

    if req.jsonrpc != "2.0" {
        let id = req.id.unwrap_or(Value::Null);
        return Some(JsonRpcResponse::err(
            id,
            JSONRPC_INVALID_REQUEST,
            "Invalid Request: jsonrpc must be \"2.0\"",
            None,
        ));
    }

    if req.id.is_none() || req.method == "notifications/initialized" {
        return None;
    }

    let id = req.id.unwrap_or(Value::Null);

    match req.method.as_str() {
        "initialize" => Some(JsonRpcResponse::ok(id, initialize_result_json())),
        "ping" => Some(JsonRpcResponse::ok(id, json!({}))),
        "tools/list" => Some(JsonRpcResponse::ok(
            id,
            json!({ "tools": tool_definitions() }),
        )),
        "resources/list" => Some(JsonRpcResponse::ok(
            id,
            json!({ "resources": resource_definitions() }),
        )),
        "tools/call" => Some(handle_tools_call(backend, ctx, id, req.params).await),
        "resources/read" => Some(handle_resources_read(backend, id, req.params).await),
        other => Some(JsonRpcResponse::err(
            id,
            JSONRPC_METHOD_NOT_FOUND,
            format!("Method not found: {other}"),
            None,
        )),
    }
}

async fn handle_tools_call<B: DtkMcpBackend>(
    backend: &B,
    mut ctx: McpCallerContext,
    id: Value,
    params: Option<Value>,
) -> JsonRpcResponse {
    let Some(params_val) = params else {
        return JsonRpcResponse::err(
            id,
            JSONRPC_INVALID_PARAMS,
            "Invalid params: missing tools/call params",
            None,
        );
    };

    let call: CallToolParams = match serde_json::from_value(params_val) {
        Ok(c) => c,
        Err(err) => {
            return JsonRpcResponse::err(
                id,
                JSONRPC_INVALID_PARAMS,
                format!("Invalid params: {err}"),
                None,
            );
        }
    };

    let args = call.arguments.unwrap_or_else(|| json!({}));

    let result: Result<Value, McpBackendError> = match call.name.as_str() {
        TOOL_PUSH_PULSE => {
            if backend.is_read_only_relay() {
                Err(McpBackendError::ForbiddenReadOnly(
                    "relay node is read-only".to_string(),
                ))
            } else {
                match serde_json::from_value::<McpPushPulseInput>(args) {
                    Ok(req) => {
                        if ctx.bearer_token.is_none() {
                            if let Some(ref tok) = req.stream_token {
                                if !tok.trim().is_empty() {
                                    ctx.bearer_token = Some(tok.trim().to_string());
                                }
                            }
                        }
                        backend
                            .push_basin_pulse(ctx, req)
                            .await
                            .and_then(serialize_tool_value)
                    }
                    Err(err) => Err(McpBackendError::InvalidParams(err.to_string())),
                }
            }
        }
        TOOL_PUSH_FACECHECK_PULSE => {
            if backend.is_read_only_relay() {
                Err(McpBackendError::ForbiddenReadOnly(
                    "relay node is read-only".to_string(),
                ))
            } else {
                backend
                    .push_facecheck_pulse(ctx, args)
                    .await
                    .and_then(serialize_tool_value)
            }
        }
        TOOL_REGISTER_BASIN => {
            if backend.is_read_only_relay() {
                Err(McpBackendError::ForbiddenReadOnly(
                    "relay node is read-only".to_string(),
                ))
            } else {
                match serde_json::from_value::<BasinRegistrationRequest>(args) {
                    Ok(req) => backend
                        .register_basin(ctx, req)
                        .await
                        .and_then(serialize_tool_value),
                    Err(err) => Err(McpBackendError::InvalidParams(err.to_string())),
                }
            }
        }
        TOOL_GET_EARTH_KEY_PULSE => backend
            .get_earth_key_pulse()
            .await
            .and_then(serialize_tool_value),
        TOOL_GET_CATALOG_AND_LIVE_STATE => backend
            .get_catalog_and_live_state()
            .await
            .and_then(serialize_tool_value),
        unknown => Err(McpBackendError::InvalidParams(format!(
            "unknown tool '{unknown}'"
        ))),
    };

    match result {
        Ok(value) => {
            let tool_result = CallToolResult::success(value);
            match serde_json::to_value(tool_result) {
                Ok(v) => JsonRpcResponse::ok(id, v),
                Err(err) => JsonRpcResponse::from_backend_error(
                    id,
                    &McpBackendError::Internal(err.to_string()),
                ),
            }
        }
        Err(err) => JsonRpcResponse::from_backend_error(id, &err),
    }
}

async fn handle_resources_read<B: DtkMcpBackend>(
    backend: &B,
    id: Value,
    params: Option<Value>,
) -> JsonRpcResponse {
    let Some(params_val) = params else {
        return JsonRpcResponse::err(
            id,
            JSONRPC_INVALID_PARAMS,
            "Invalid params: missing resources/read params",
            None,
        );
    };

    let read_params: ReadResourceParams = match serde_json::from_value(params_val) {
        Ok(p) => p,
        Err(err) => {
            return JsonRpcResponse::err(
                id,
                JSONRPC_INVALID_PARAMS,
                format!("Invalid params: {err}"),
                None,
            );
        }
    };

    if !is_known_resource_uri(&read_params.uri) {
        return JsonRpcResponse::from_backend_error(
            id,
            &McpBackendError::NotFound(format!("unknown resource '{}'", read_params.uri)),
        );
    }

    match backend.read_resource(&read_params.uri).await {
        Ok(value) => {
            let res = ReadResourceResult::json(&read_params.uri, &value);
            match serde_json::to_value(res) {
                Ok(v) => JsonRpcResponse::ok(id, v),
                Err(err) => JsonRpcResponse::from_backend_error(
                    id,
                    &McpBackendError::Internal(err.to_string()),
                ),
            }
        }
        Err(err) => JsonRpcResponse::from_backend_error(id, &err),
    }
}

fn serialize_tool_value<T: serde::Serialize>(value: T) -> Result<Value, McpBackendError> {
    serde_json::to_value(value).map_err(|e| McpBackendError::Internal(e.to_string()))
}

/// Standalone Axum handler for `GET /mcp` (`text/event-stream`).
///
/// Emits an initial `catalog_sync` event followed by `1 Hz` `tick_delta` events
/// from `backend.subscribe_stream_deltas()`. Returns HTTP `503` if the node is
/// an unsynced relay.
pub async fn handle_mcp_get_sse<B: DtkMcpBackend>(State(backend): State<Arc<B>>) -> Response {
    if backend.is_read_only_relay() && !backend.is_relay_synced().await {
        return (StatusCode::SERVICE_UNAVAILABLE, "RELAY_NOT_SYNCED").into_response();
    }

    let rx = backend.subscribe_stream_deltas();
    let catalog_state = match backend.get_catalog_and_live_state().await {
        Ok(state) => state,
        Err(McpBackendError::NotSynced(msg)) => {
            return (StatusCode::SERVICE_UNAVAILABLE, msg).into_response();
        }
        Err(err) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response();
        }
    };

    let catalog_json = match serde_json::to_string(&catalog_state) {
        Ok(json) => json,
        Err(err) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response();
        }
    };

    let initial_event = Event::default().event("catalog_sync").data(catalog_json);

    let delta_stream = stream::unfold(rx, |mut rx| async move {
        loop {
            match rx.recv().await {
                Ok(envelope) => match serde_json::to_string(&envelope) {
                    Ok(json) => {
                        let ev = Event::default().event("tick_delta").data(json);
                        return Some((Ok::<Event, Infallible>(ev), rx));
                    }
                    Err(err) => {
                        tracing::warn!(error = %err, "failed to serialize StreamDeltaEnvelope for SSE");
                    }
                },
                Err(broadcast::error::RecvError::Lagged(skipped)) => {
                    tracing::debug!(skipped, "mcp sse subscriber lagged; continuing stream");
                    continue;
                }
                Err(broadcast::error::RecvError::Closed) => {
                    return None;
                }
            }
        }
    });

    let combined = stream::once(ready(Ok::<Event, Infallible>(initial_event))).chain(delta_stream);

    Sse::new(combined)
        .keep_alive(
            KeepAlive::new()
                .interval(Duration::from_secs(15))
                .text("keepalive"),
        )
        .into_response()
}
