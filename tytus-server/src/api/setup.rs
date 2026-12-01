use axum::{Json, extract::State, http::StatusCode};
use serde::Deserialize;
use zeroize::Zeroizing;

use super::error::ApiError;
use crate::{
    nodes::{NodeRecord, RepositoryError},
    state::AppState,
};

#[derive(Deserialize)]
pub struct SetupRequest {
    name: String,
    passphrase: Zeroizing<String>,
}

pub async fn setup(
    State(state): State<AppState>,
    Json(request): Json<SetupRequest>,
) -> Result<StatusCode, ApiError> {
    validate(&request.name, &request.passphrase)?;
    if state.nodes.own().await?.is_some() {
        return Err(RepositoryError::AlreadyExists.into());
    }

    let argon2_permit = state
        .argon2_permits
        .clone()
        .try_acquire_owned()
        .map_err(|_| ApiError::Busy)?;

    let SetupRequest { name, passphrase } = request;
    let (node_record, master_key) = tokio::task::spawn_blocking(move || {
        let _argon2_permit = argon2_permit;
        NodeRecord::new(name, &passphrase)
    })
    .await?;

    state.nodes.insert_own(&node_record).await?;
    state.unlock(node_record.id, master_key).await?;
    Ok(StatusCode::CREATED)
}

fn validate(name: &str, passphrase: &str) -> Result<(), ApiError> {
    if !(1_usize..=64_usize).contains(&name.chars().count()) {
        return Err(ApiError::BadRequest("invalid name length"));
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(ApiError::BadRequest("invalid characters in name"));
    }
    if !(15_usize..=1024_usize).contains(&passphrase.chars().count()) {
        return Err(ApiError::BadRequest("invalid passphrase length"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use axum::{
        body::Body,
        http::{Request, header},
        response::Response,
    };
    use tower::ServiceExt;

    use super::*;
    use crate::{app::app, key_file, test_support};

    async fn post_setup(state: &AppState, body: &'static str) -> Response {
        let request = Request::post("/api/v1/setup")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body))
            .unwrap();
        app(state.clone()).oneshot(request).await.unwrap()
    }

    #[tokio::test]
    async fn creates_own_record() {
        let (state, dir) = test_support::app_state().await;
        let body = r#"{"name": "alice", "passphrase": "correct horse battery staple"}"#;

        let response = post_setup(&state, body).await;
        assert_eq!(response.status(), StatusCode::CREATED);

        let node_record = state.nodes.own().await.unwrap().unwrap();
        assert_eq!(node_record.name, "alice");
        assert!(
            node_record
                .unwrap_master_key("correct horse battery staple")
                .is_ok()
        );

        let (node_id, _) = key_file::read(&dir.path().join("tytus.key"))
            .unwrap()
            .unwrap();
        assert_eq!(node_id, node_record.id);
    }

    #[tokio::test]
    async fn rejects_second_setup() {
        let (state, _dir) = test_support::app_state().await;
        let first = r#"{"name": "alice", "passphrase": "correct horse battery staple"}"#;
        let second = r#"{"name": "bob", "passphrase": "another long passphrase"}"#;
        post_setup(&state, first).await;

        let response = post_setup(&state, second).await;
        assert_eq!(response.status(), StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn rejects_invalid_name() {
        let (state, _dir) = test_support::app_state().await;
        let body = r#"{"name": "alice smith", "passphrase": "correct horse battery staple"}"#;

        let response = post_setup(&state, body).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert!(state.nodes.own().await.unwrap().is_none());
    }

    #[test]
    fn counts_passphrase_characters() {
        assert!(validate("alice", "zażółćgęśląjaźń").is_ok());
        assert!(validate("alice", "zażółćgęśląjaź").is_err());
    }
}
