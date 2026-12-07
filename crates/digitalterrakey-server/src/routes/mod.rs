pub mod forge;
pub mod ingest;
pub mod insights;
pub mod keys;
pub mod lighthouses;
pub mod public;
pub mod stream;
pub mod threats;

use crate::state::{AppState, NodeMode};
use axum::body::Bytes;
use axum::extract::{ConnectInfo, DefaultBodyLimit, Extension, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use digitalterrakey_domain::{ApiErrorBody, ARCHITECT_VERSION};
use digitalterrakey_ingestors::IngestMessage;
use digitalterrakey_mcp::{
    handle_mcp_get_sse, handle_mcp_post_with_context, McpCallerContext, McpCoarseGeo,
};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::mpsc::{error::TrySendError, Permit, Sender};
use tower_http::cors::{AllowOrigin, Any, CorsLayer};
use utoipa::OpenApi;
use uuid::Uuid;

const MCP_MAX_BODY_BYTES: usize = 64 * 1024;
const DEFAULT_CORS_ORIGINS: &[&str] = &[
    "https://digitalterrakey.com",
    "https://www.digitalterrakey.com",
    "http://localhost:3000",
    "http://localhost:8080",
    "http://127.0.0.1:8080",
];

pub struct HttpError {
    pub status: StatusCode,
    pub code: &'static str,
    pub message: String,
}

impl HttpError {
    pub fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status,
            code,
            message: message.into(),
        }
    }

    pub(crate) fn db(err: impl std::fmt::Display) -> Self {
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "DB_ERROR",
            err.to_string(),
        )
    }
}

impl IntoResponse for HttpError {
    fn into_response(self) -> Response {
        let body = ApiErrorBody {
            error_code: self.code.to_string(),
            message: self.message,
            architect_version: ARCHITECT_VERSION.to_string(),
            request_id: Uuid::new_v4().to_string(),
        };
        (self.status, Json(body)).into_response()
    }
}

pub(crate) fn now_sec() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub(crate) fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub(crate) fn now_ns() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0)
}

pub(crate) fn require_admin_api_key(
    state: &AppState,
    headers: &HeaderMap,
    message: &str,
) -> Result<(), HttpError> {
    let api_key = headers.get("x-api-key").and_then(|v| v.to_str().ok());
    if !state.verify_admin_key(api_key) {
        return Err(HttpError::new(
            StatusCode::UNAUTHORIZED,
            "INVALID_SIGNATURE",
            message,
        ));
    }
    Ok(())
}

pub(crate) fn require_api_key(
    state: &AppState,
    headers: &HeaderMap,
    message: &str,
) -> Result<(), HttpError> {
    let api_key = headers.get("x-api-key").and_then(|v| v.to_str().ok());
    if !(state.verify_api_key(api_key) || state.verify_admin_key(api_key)) {
        return Err(HttpError::new(
            StatusCode::UNAUTHORIZED,
            "INVALID_SIGNATURE",
            message,
        ));
    }
    Ok(())
}

pub(crate) async fn require_scoped_api_key(
    state: &AppState,
    headers: &HeaderMap,
    required_scope: &str,
    message: &str,
) -> Result<(), HttpError> {
    let key = headers.get("x-api-key").and_then(|v| v.to_str().ok());
    if state.verify_api_key(key) || state.verify_admin_key(key) {
        return Ok(());
    }
    if let Some(k) = key {
        let hashed = crate::state::sha256_hex(k);
        if let Ok(Some(scopes)) = state.store.lock().await.find_api_key_scopes(&hashed) {
            if scopes.iter().any(|s| s == required_scope || s == "*") {
                return Ok(());
            }
        }
    }
    Err(HttpError::new(
        StatusCode::UNAUTHORIZED,
        "INVALID_SIGNATURE",
        message,
    ))
}

pub(crate) fn parse_commitment_hex(hex_opt: Option<&str>) -> Result<Option<[u8; 32]>, HttpError> {
    match hex_opt {
        Some(hex_str) => {
            let bytes = hex::decode(hex_str).map_err(|_| {
                HttpError::new(
                    StatusCode::BAD_REQUEST,
                    "INVALID_COMMITMENT",
                    "expected 64 hex chars",
                )
            })?;
            let arr: [u8; 32] = bytes.try_into().map_err(|_| {
                HttpError::new(
                    StatusCode::BAD_REQUEST,
                    "INVALID_COMMITMENT",
                    "expected 32 bytes",
                )
            })?;
            Ok(Some(arr))
        }
        None => Ok(None),
    }
}

pub(crate) fn try_send_ingest(
    tx: &Sender<IngestMessage>,
    msg: IngestMessage,
) -> Result<(), HttpError> {
    match tx.try_send(msg) {
        Ok(()) | Err(TrySendError::Closed(_)) => Ok(()),
        Err(TrySendError::Full(_)) => Err(HttpError::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "INGEST_QUEUE_FULL",
            "ingest queue is full; retry later",
        )),
    }
}

pub(crate) fn reserve_ingest_permit(
    tx: &Sender<IngestMessage>,
) -> Result<Option<Permit<'_, IngestMessage>>, HttpError> {
    match tx.try_reserve() {
        Ok(permit) => Ok(Some(permit)),
        Err(TrySendError::Closed(())) => Ok(None),
        Err(TrySendError::Full(())) => Err(HttpError::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "INGEST_QUEUE_FULL",
            "ingest queue is full; retry later",
        )),
    }
}

#[derive(OpenApi)]
#[openapi(
    info(title = "DigitalTerraKey Core API", version = "1.0.0"),
    paths(
        public::well_known,
        public::architect_versions,
        public::openapi_json,
        public::health,
        public::health_metrics,
        public::buoys,
        public::get_genesis,
        public::get_catalog_v1,
        public::stream_snapshot,
        public::beacon_latest,
        public::beacon_by_tick,
        public::beacon_proof,
        public::list_reefs,
        public::probe_scan,
        public::list_fish_snapshots,
        public::get_fish_profile,
        lighthouses::list_lighthouses,
        lighthouses::dock_at_lighthouse,
        lighthouses::list_lighthouse_arrivals,
        threats::ingest_honeypot,
        threats::simulate_kraken,
        threats::list_threat_alerts,
        insights::list_ping_currents,
        insights::get_heatmap,
        insights::get_top_places,
        insights::issue_data_api_key,
        keys::derive_key,
        stream::ws_stream,
        forge::create_session,
        forge::pick_digit,
        forge::finalize_session,
        ingest::ingest_account_event,
        ingest::ingest_facecheck_pulse,
    )
)]
pub struct ApiDoc;

async fn reject_relay_mutations(
    State(state): State<Arc<AppState>>,
    req: axum::extract::Request,
    next: Next,
) -> Response {
    if state.config.node_mode == NodeMode::Relay
        && !matches!(*req.method(), Method::GET | Method::HEAD)
        && !(req.method() == Method::POST && req.uri().path() == "/mcp")
    {
        return HttpError::new(
            StatusCode::FORBIDDEN,
            "RELAY_READ_ONLY",
            "relay nodes are read-only verifying mirrors",
        )
        .into_response();
    }
    next.run(req).await
}

async fn mcp_post_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    maybe_connect_info: Option<Extension<ConnectInfo<SocketAddr>>>,
    body: Bytes,
) -> Response {
    let mut ctx = McpCallerContext::from_headers(&headers);
    let peer_ip = maybe_connect_info.map(|Extension(ConnectInfo(addr))| addr.ip());
    let client_ip = state.mmdb.extract_client_ip(peer_ip, &headers);
    let (ip_window_hash, coarse_geo) = state.mmdb.resolve_and_discard(client_ip, now_sec() / 60);
    ctx.ip_window_hash = ip_window_hash;
    ctx.coarse_geo = coarse_geo.map(|g| McpCoarseGeo {
        approx_city: g.approx_city,
        approx_country: g.approx_country,
        approx_lat: g.approx_lat,
        approx_lon: g.approx_lon,
        quadkey_z9: g.quadkey_z9,
        precision_km: g.precision_km,
    });
    let backend = state.mcp_backend();
    handle_mcp_post_with_context(backend.as_ref(), ctx, &body).await
}

async fn mcp_get_sse_handler(State(state): State<Arc<AppState>>) -> Response {
    let backend = state.mcp_backend();
    handle_mcp_get_sse(State(backend)).await
}

pub fn build_cors_layer(cors_origins: &[String]) -> CorsLayer {
    let base = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST, Method::HEAD, Method::OPTIONS])
        .allow_headers(Any);

    if cors_origins.is_empty() {
        let defaults: Vec<HeaderValue> = DEFAULT_CORS_ORIGINS
            .iter()
            .filter_map(|origin| HeaderValue::from_str(origin).ok())
            .collect();
        return base.allow_origin(AllowOrigin::list(defaults));
    }

    if cors_origins.iter().any(|origin| origin.trim() == "*") {
        return base.allow_origin(Any);
    }

    let configured: Vec<HeaderValue> = cors_origins
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .filter_map(|origin| HeaderValue::from_str(origin).ok())
        .collect();
    base.allow_origin(AllowOrigin::list(configured))
}

pub fn build_router(state: Arc<AppState>) -> Router {
    let is_relay = state.config.node_mode == NodeMode::Relay;
    let cors_layer = build_cors_layer(&state.config.cors_origins);
    let mcp_subrouter = Router::new()
        .route("/mcp", post(mcp_post_handler).get(mcp_get_sse_handler))
        .layer(DefaultBodyLimit::max(MCP_MAX_BODY_BYTES));

    let mut router = Router::new()
        .route("/favicon.svg", get(public::favicon_svg))
        .route("/logo.svg", get(public::logo_svg))
        .route("/.well-known/digitalterrakey.json", get(public::well_known))
        .route("/v1/architect/versions", get(public::architect_versions))
        .route("/v1/openapi.json", get(public::openapi_json))
        .route("/v1/health", get(public::health))
        .route("/v1/health/metrics", get(public::health_metrics))
        .route("/v1/buoys", get(public::buoys))
        .route("/v1/genesis", get(public::get_genesis))
        .route("/v1/catalog/v1", get(public::get_catalog_v1))
        .route("/v1/stream/snapshot", get(public::stream_snapshot))
        .route("/v1/lighthouses", get(lighthouses::list_lighthouses))
        .route(
            "/v1/lighthouses/{lighthouse_id}/dock",
            post(lighthouses::dock_at_lighthouse),
        )
        .route(
            "/v1/lighthouses/{lighthouse_id}/arrivals",
            get(lighthouses::list_lighthouse_arrivals),
        )
        .route("/v1/threat/honeypot", post(threats::ingest_honeypot))
        .route("/v1/threat/kraken/simulate", post(threats::simulate_kraken))
        .route("/v1/threat/alerts", get(threats::list_threat_alerts))
        .route("/v1/ping/currents", get(insights::list_ping_currents))
        .route("/v1/insights/heatmap", get(insights::get_heatmap))
        .route("/v1/insights/top-places", get(insights::get_top_places))
        .route("/v1/data/api-keys", post(insights::issue_data_api_key))
        .route(
            "/v1/fish/{fish_id}/snapshots",
            get(public::list_fish_snapshots),
        )
        .route("/v1/fish/{fish_id}/profile", get(public::get_fish_profile))
        .route("/v1/beacon/latest", get(public::beacon_latest))
        .route("/v1/beacon/{tick}", get(public::beacon_by_tick))
        .route(
            "/v1/beacon/{tick}/proof/{buoy_id}",
            get(public::beacon_proof),
        )
        .route("/v1/reefs", get(public::list_reefs))
        .route("/v1/probe/scan", post(public::probe_scan))
        .route("/v1/stream", get(stream::ws_stream))
        .route("/v1/forge/session", post(forge::create_session))
        .route("/v1/forge/{id}/pick", post(forge::pick_digit))
        .route("/v1/forge/{id}/finalize", post(forge::finalize_session))
        .route("/v1/keys/derive", post(keys::derive_key))
        .route("/v1/accounts/events", post(ingest::ingest_account_event))
        .route(
            "/v1/ingest/facecheck/pulse",
            post(ingest::ingest_facecheck_pulse),
        )
        .merge(mcp_subrouter);
    if is_relay {
        router = router.layer(middleware::from_fn_with_state(
            state.clone(),
            reject_relay_mutations,
        ));
    }
    router
        .layer(cors_layer)
        .with_state(state)
}
