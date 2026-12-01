use axum::{Json, extract::State, http::StatusCode};
use serde::Deserialize;
use zeroize::Zeroizing;

use super::error::ApiError;
use crate::{
    state::AppState,
    users::{RepositoryError, User},
};

#[derive(Deserialize)]
pub struct SetupRequest {
    username: String,
    passphrase: Zeroizing<String>,
}

pub async fn setup(
    State(state): State<AppState>,
    Json(request): Json<SetupRequest>,
) -> Result<StatusCode, ApiError> {
    validate(&request.username, &request.passphrase)?;
    if state.users.owner().await?.is_some() {
        return Err(RepositoryError::OwnerExists.into());
    }

    let SetupRequest {
        username,
        passphrase,
    } = request;
    let (owner, master_key) =
        tokio::task::spawn_blocking(move || User::new(username, &passphrase)).await?;

    state.users.insert_owner(&owner).await?;
    state.set_master_key(master_key);
    Ok(StatusCode::CREATED)
}

fn validate(username: &str, passphrase: &str) -> Result<(), ApiError> {
    if !(1_usize..=64_usize).contains(&username.chars().count()) {
        return Err(ApiError::BadRequest("invalid username length"));
    }
    if !username
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(ApiError::BadRequest("invalid characters in username"));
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
    use sqlx::SqlitePool;
    use tower::ServiceExt;

    use super::*;
    use crate::{app::app, db, users::UserRepository};

    async fn post_setup(pool: &SqlitePool, body: &'static str) -> Response {
        let request = Request::post("/api/v1/setup")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body))
            .unwrap();
        app(pool.clone()).oneshot(request).await.unwrap()
    }

    #[tokio::test]
    async fn creates_owner() {
        let pool = db::memory().await;
        let body = r#"{"username": "alice", "passphrase": "correct horse battery staple"}"#;

        let response = post_setup(&pool, body).await;
        assert_eq!(response.status(), StatusCode::CREATED);

        let owner = UserRepository::new(pool).owner().await.unwrap().unwrap();
        assert_eq!(owner.username, "alice");
        assert!(
            owner
                .unwrap_master_key("correct horse battery staple")
                .is_ok()
        );
    }

    #[tokio::test]
    async fn rejects_second_setup() {
        let pool = db::memory().await;
        let first = r#"{"username": "alice", "passphrase": "correct horse battery staple"}"#;
        let second = r#"{"username": "bob", "passphrase": "another long passphrase"}"#;
        post_setup(&pool, first).await;

        let response = post_setup(&pool, second).await;
        assert_eq!(response.status(), StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn rejects_invalid_username() {
        let pool = db::memory().await;
        let body = r#"{"username": "alice smith", "passphrase": "correct horse battery staple"}"#;

        let response = post_setup(&pool, body).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert!(UserRepository::new(pool).owner().await.unwrap().is_none());
    }

    #[test]
    fn counts_passphrase_characters() {
        assert!(validate("alice", "zażółćgęśląjaźń").is_ok());
        assert!(validate("alice", "zażółćgęśląjaź").is_err());
    }
}
