mod app;

use tokio::{net::TcpListener, signal};

const BANNER: &str = include_str!("banner.txt");
const HOST: &str = "0.0.0.0";
const PORT: u16 = 1923;

#[tokio::main]
async fn main() {
    print!("{BANNER}");
    tracing_subscriber::fmt::init();

    let listener = TcpListener::bind((HOST, PORT))
        .await
        .expect("failed to bind");
    tracing::info!("listening on {HOST}:{PORT}");

    axum::serve(listener, app::app())
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("server error");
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
