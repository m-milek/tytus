mod app;
mod config;
mod db;

use std::process::ExitCode;

use tokio::{net::TcpListener, signal};

const BANNER: &str = include_str!("banner.txt");

#[tokio::main]
async fn main() -> ExitCode {
    print!("{BANNER}");
    tracing_subscriber::fmt::init();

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

    let listener = TcpListener::bind(config.listen)
        .await
        .expect("failed to bind");
    tracing::info!("listening on {}", config.listen);

    axum::serve(listener, app::app(pool))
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
