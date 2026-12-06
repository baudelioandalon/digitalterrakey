use digitalterrakey_ingestors::spawn_live_ingestors;
use digitalterrakey_server::build_router;
use digitalterrakey_server::state::{AppConfig, AppState};
use digitalterrakey_server::ticker::spawn_tick_loop;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .json()
        .init();

    let cfg = AppConfig::from_env();
    let bind_addr = cfg.bind_addr.clone();
    let enable_live = cfg.enable_live_ingestors;
    let state = AppState::new(cfg).expect("initialize DigitalTerraKey Core state");

    let rx = state.ingest_rx.lock().await.take().expect("ingest receiver");
    let _tick_handle = spawn_tick_loop(state.clone(), rx);
    if enable_live {
        let _ingestors = spawn_live_ingestors(state.ingest_tx.clone());
    }

    let app = build_router(state);
    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .expect("bind TCP listener");
    tracing::info!(bind_addr = %bind_addr, "DigitalTerraKey Core listening");
    axum::serve(listener, app).await.expect("serve HTTP");
}
