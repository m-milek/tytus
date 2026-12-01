mod auth;
mod error;
mod health;
mod setup;

use axum::{
    Router,
    http::StatusCode,
    middleware,
    routing::{get, post},
};

use crate::state::AppState;

pub fn router(state: &AppState) -> Router<AppState> {
    let protected = Router::new()
        .route("/session", get(|| async { StatusCode::NO_CONTENT }))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth::require_session,
        ));

    Router::new()
        .route("/health", get(health::health))
        .route("/setup", post(setup::setup))
        .route("/login", post(auth::login))
        .route("/logout", post(auth::logout))
        .merge(protected)
}
