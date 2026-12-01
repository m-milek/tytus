use axum::{Json, extract::State, http::StatusCode};
use axum_extra::extract::cookie::CookieJar;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::{
    app::state::AppState,
    platform::{auth, http_error::ApiError},
};

#[derive(Deserialize)]
pub struct SetupRequest {
    name: String,
    passphrase: Zeroizing<String>,
}

#[derive(Deserialize)]
pub struct LoginRequest {
    passphrase: Zeroizing<String>,
}

#[derive(Deserialize)]
pub struct ChangePassphraseRequest {
    old_passphrase: Zeroizing<String>,
    new_passphrase: Zeroizing<String>,
}

#[derive(Serialize)]
pub struct SetupStatusResponse {
    is_set_up: bool,
}

pub async fn get_setup_status(
    State(state): State<AppState>,
) -> Result<Json<SetupStatusResponse>, ApiError> {
    let is_set_up = state.node_service.is_set_up().await?;
    Ok(Json(SetupStatusResponse { is_set_up }))
}

pub async fn set_up_node(
    State(state): State<AppState>,
    Json(request): Json<SetupRequest>,
) -> Result<StatusCode, ApiError> {
    state
        .node_service
        .set_up(request.name, request.passphrase)
        .await?;
    Ok(StatusCode::CREATED)
}

pub async fn log_in(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(request): Json<LoginRequest>,
) -> Result<(CookieJar, StatusCode), ApiError> {
    state.node_service.log_in(request.passphrase).await?;
    let session_token = state.sessions.create();
    let session_cookie = auth::session_cookie(session_token, state.config.secure_cookies);
    Ok((jar.add(session_cookie), StatusCode::NO_CONTENT))
}

pub async fn log_out(State(state): State<AppState>, jar: CookieJar) -> (CookieJar, StatusCode) {
    if let Some(session_cookie) = jar.get(auth::SESSION_COOKIE) {
        state.sessions.remove(session_cookie.value());
    }
    (jar.remove(auth::removal_cookie()), StatusCode::NO_CONTENT)
}

pub async fn check_session() -> StatusCode {
    StatusCode::NO_CONTENT
}

pub async fn change_passphrase(
    State(state): State<AppState>,
    Json(request): Json<ChangePassphraseRequest>,
) -> Result<StatusCode, ApiError> {
    state
        .node_service
        .change_passphrase(request.old_passphrase, request.new_passphrase)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests;
