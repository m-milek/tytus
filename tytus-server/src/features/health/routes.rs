use axum::{Router, routing::get};

use super::controller;
use crate::app::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new().route("/health", get(controller::check_health))
}
