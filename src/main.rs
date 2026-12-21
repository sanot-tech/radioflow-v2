//! 🧊 CUBE: relay-main
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: process entry point; reads env, composes adapters and serves the router.
//! 🔲 FACES: input → env vars | output → listening socket | errors → startup error
//! 🧬 KIND: Root | REPLACE: wiring only; no business logic here
//! 🧩 NEIGHBORS: app state, catalogue, AI, token | ⚡ PATH: signal/event driven, no timers
use radioflow::cubes::gate::cube_ai_gateway::GatewayAssistant;
use radioflow::cubes::gate::cube_radio_browser::RadioBrowser;
use radioflow::cubes::gate::cube_token::TokenSigner;
use radioflow::ports::port_assistant::Assistant;
use radioflow::ports::port_catalogue::Catalogue;
use std::sync::Arc;
use tracing_subscriber::{EnvFilter, fmt, prelude::*};

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_owned())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::registry().with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"))).with(fmt::layer().with_target(false).compact()).init();
    // Container platforms (Vercel Docker Functions) provide PORT and expect 0.0.0.0.
    // Local runs keep 127.0.0.1:8787 unless RF_HOST/RF_PORT are set explicitly.
    let injected_port = std::env::var("PORT").ok();
    let default_host = if injected_port.is_some() { "0.0.0.0" } else { "127.0.0.1" };
    let host = env_or("RF_HOST", default_host);
    let raw_port = std::env::var("RF_PORT").unwrap_or_else(|_| injected_port.unwrap_or_else(|| "8787".to_owned()));
    let port: u16 = raw_port.parse().unwrap_or(8787);
    let max_streams: usize = env_or("RF_MAX_STREAMS", "200").parse().unwrap_or(200);
    let secret = env_or("RF_TOKEN_SECRET", "radioflow-dev-secret-change-me");
    let net_client = reqwest::Client::builder().user_agent("RadioFlow/0.2").redirect(reqwest::redirect::Policy::limited(5)).build()?;
    let relay_client = reqwest::Client::builder().user_agent("RadioFlow/0.2").redirect(reqwest::redirect::Policy::none()).build()?;
    let catalogue: Arc<dyn Catalogue> = Arc::new(RadioBrowser::new(net_client.clone()));
    let ai_base = env_or("RF_AI_BASE_URL", "https://ai-gateway.gateway.ai/api/v1");
    let ai_model = env_or("RF_AI_MODEL", "gateway/reflection/beam-free");
    let ai_key = std::env::var("RF_AI_API_KEY").unwrap_or_default();
    let ai_configured = !ai_key.is_empty();
    let assistant: Arc<dyn Assistant> = Arc::new(GatewayAssistant::new(net_client, catalogue.clone(), ai_base, ai_model, ai_key));
    let state = radioflow::AppState::new(catalogue, assistant, TokenSigner::new(secret), relay_client, max_streams).with_ai_flag(ai_configured);
    let app = radioflow::build_router(state);
    let ip: std::net::IpAddr = host.parse().map_err(|_| format!("RF_HOST must be an IP address, got {host:?}"))?;
    let addr = std::net::SocketAddr::from((ip, port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(%addr, max_streams, "radioflow relay listening");
    axum::serve(listener, app).with_graceful_shutdown(shutdown_signal()).await?;
    tracing::info!("relay stopped cleanly");
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::warn!(%error, "ctrl_c handler unavailable");
        }
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => tracing::warn!(%error, "SIGTERM handler unavailable"),
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! { () = ctrl_c => {}, () = terminate => {} }
}
