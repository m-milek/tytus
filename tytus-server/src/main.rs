mod app;
mod features;
mod platform;
#[cfg(test)]
mod test_support;

use std::process::ExitCode;

use tokio::{net::TcpListener, signal};

use crate::{
    app::state::AppState,
    platform::{config, db},
};

const BANNER: &str = include_str!("banner.txt");
const VERSION: &str = match option_env!("VERSION") {
    Some(version) => version,
    None => "dev",
};
const GIT_COMMIT: &str = match option_env!("GIT_COMMIT") {
    Some(commit) => commit,
    None => "unknown",
};

#[tokio::main]
async fn main() -> ExitCode {
    print!("{BANNER}");
    tracing_subscriber::fmt::init();
    tracing::info!("tytus {VERSION} ({GIT_COMMIT})");

    let config = match config::load() {
        Ok(config) => config,
        Err(e) => {
            tracing::error!("{e}");
            return ExitCode::FAILURE;
        }
    };

    let pool = match db::connect(&config.database).await {
        Ok(pool) => pool,
        Err(e) => {
            tracing::error!("{e}");
            return ExitCode::FAILURE;
        }
    };

    let state = AppState::new(pool, config.clone());
    if let Err(e) = state.node_service.load_key_file().await {
        tracing::error!("{e}");
        return ExitCode::FAILURE;
    }

    let listener = TcpListener::bind(config.listen)
        .await
        .expect("failed to bind");
    tracing::info!("listening on {}", config.listen);

    axum::serve(listener, app::app(state))
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("server error");
    ExitCode::SUCCESS
}

async fn shutdown_signal() {
    let ctrl_c = async { signal::ctrl_c().await.expect("failed to listen for ctrl-c") };

    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to listen for SIGTERM")
            .recv()
            .await;
    };

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
