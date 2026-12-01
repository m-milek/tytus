mod controller;
mod model;
mod repository;
mod service;
mod validation;

use axum::{
    Router, middleware,
    routing::{get, post, put},
};

pub use model::NodeRecord;
pub use repository::{NodeRepository, RepositoryError};
pub use service::{NodeError, NodeService};

use crate::{app::state::AppState, platform::auth};

pub fn routes(state: &AppState) -> Router<AppState> {
    let protected_routes = Router::new()
        .route("/session", get(controller::check_session))
        .route("/passphrase", put(controller::change_passphrase))
        .route_layer(middleware::from_fn_with_state(
            state.sessions.clone(),
            auth::require_session,
        ));

    Router::new()
        .route("/setup", post(controller::set_up_node))
        .route("/login", post(controller::log_in))
        .route("/logout", post(controller::log_out))
        .merge(protected_routes)
}
