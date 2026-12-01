mod auth;
mod error;
mod health;
mod setup;

use axum::{
    Router,
    routing::{get, post},
};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/health", get(health::health))
        .route("/setup", post(setup::setup))
        .route("/login", post(auth::login))
        .route("/logout", post(auth::logout))
}
