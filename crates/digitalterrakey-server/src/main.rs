use digitalterrakey_ingestors::spawn_live_ingestors;
use digitalterrakey_server::build_router;
use digitalterrakey_server::relay::{derive_ws_stream_url, spawn_relay_loop};
use digitalterrakey_server::state::{AppConfig, AppState, NodeMode};
use digitalterrakey_server::ticker::spawn_priority_tick_loop;
use std::net::SocketAddr;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .json()
        .init();

    let mut cfg = AppConfig::from_env().expect("parse DigitalTerraKey environment configuration");
    cfg.apply_cli_args(std::env::args().skip(1))
        .expect("parse DigitalTerraKey CLI arguments");

    let bind_addr = cfg.bind_addr.clone();
    let enable_live = cfg.enable_live_ingestors;
    let node_mode = cfg.node_mode;
    let upstream_url = cfg.upstream_url.clone();
    let state = AppState::new(cfg).expect("initialize DigitalTerraKey Core state");

    let _background_handle = match node_mode {
        NodeMode::Primary => {
            let physical_rx = state
                .ingest_rx
                .lock()
                .await
                .take()
                .expect("physical ingest receiver");
            let verified_rx = state
                .verified_rx
                .lock()
                .await
                .take()
                .expect("verified ingest receiver");
            let public_mcp_rx = state
                .public_mcp_rx
                .lock()
                .await
                .take()
                .expect("public mcp ingest receiver");
            let tick_handle =
                spawn_priority_tick_loop(state.clone(), physical_rx, verified_rx, public_mcp_rx);
            if enable_live {
                let _ingestors = spawn_live_ingestors(state.ingest_tx.clone());
            }
            tick_handle
        }
        NodeMode::Relay => {
            let upstream = upstream_url
                .filter(|u| !u.trim().is_empty())
                .expect("DIGITALTERRAKEY_UPSTREAM_URL or --upstream is required in relay mode");
            derive_ws_stream_url(&upstream).expect("valid upstream HTTP(S) URL for relay mode");
            spawn_relay_loop(state.clone(), upstream)
        }
    };

    let app = build_router(state);
    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .expect("bind TCP listener");
    tracing::info!(bind_addr = %bind_addr, ?node_mode, "DigitalTerraKey Core listening");
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .expect("serve HTTP");
}
