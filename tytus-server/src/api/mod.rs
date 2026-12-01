mod auth;
mod error;
mod health;
mod passphrase;
mod setup;
mod validation;

use axum::{
    Router,
    http::StatusCode,
    middleware,
    routing::{get, post, put},
};

use crate::state::AppState;

pub fn router(state: &AppState) -> Router<AppState> {
    let protected = Router::new()
        .route("/session", get(|| async { StatusCode::NO_CONTENT }))
        .route("/passphrase", put(passphrase::change_passphrase))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth::require_session,
        ));

    Router::new()
        .route("/health", get(health::check_health))
        .route("/setup", post(setup::set_up_node))
        .route("/login", post(auth::login))
        .route("/logout", post(auth::logout))
        .merge(protected)
}
