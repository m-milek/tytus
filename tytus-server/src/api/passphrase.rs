use axum::{Json, extract::State, http::StatusCode};
use serde::Deserialize;
use zeroize::Zeroizing;

use super::{error::ApiError, validation::validate_passphrase};
use crate::state::AppState;

#[derive(Deserialize)]
pub struct ChangePassphraseRequest {
    old_passphrase: Zeroizing<String>,
    new_passphrase: Zeroizing<String>,
}

pub async fn change_passphrase(
    State(state): State<AppState>,
    Json(request): Json<ChangePassphraseRequest>,
) -> Result<StatusCode, ApiError> {
    validate_passphrase(&request.new_passphrase)?;
    let argon2_permit = state.try_argon2_permit()?;
    let node_record = state
        .nodes
        .find_own_record()
        .await?
        .ok_or(ApiError::NotSetUp)?;

    let changed_node_record = tokio::task::spawn_blocking(move || {
        let _argon2_permit = argon2_permit;
        let mut node_record = node_record;
        node_record
            .change_passphrase(&request.old_passphrase, &request.new_passphrase)
            .map(|()| node_record)
    })
    .await??;

    state.nodes.update(&changed_node_record).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use axum::http::Request;

    use super::*;
    use crate::test_support;

    const OLD_PASSPHRASE: &str = "correct horse battery staple";
    const NEW_PASSPHRASE: &str = "another long passphrase";

    fn change_body(old_passphrase: &str, new_passphrase: &str) -> String {
        format!(r#"{{"old_passphrase": "{old_passphrase}", "new_passphrase": "{new_passphrase}"}}"#)
    }

    async fn put_passphrase(state: &AppState, body: &str, cookie: Option<&str>) -> StatusCode {
        let request = Request::put("/api/v1/passphrase");
        test_support::send_request(state, request, body, cookie)
            .await
            .status()
    }

    async fn stored_passphrase_works(state: &AppState, passphrase: &str) -> bool {
        let node_record = state.nodes.find_own_record().await.unwrap().unwrap();
        node_record.unwrap_master_key(passphrase).is_ok()
    }

    #[tokio::test]
    async fn changes_passphrase() {
        let (state, _dir) = test_support::set_up_test_node(OLD_PASSPHRASE).await;
        let cookie = test_support::log_in_and_get_cookie(&state, OLD_PASSPHRASE).await;

        let body = change_body(OLD_PASSPHRASE, NEW_PASSPHRASE);
        let status = put_passphrase(&state, &body, Some(&cookie)).await;

        assert_eq!(status, StatusCode::NO_CONTENT);
        assert!(stored_passphrase_works(&state, NEW_PASSPHRASE).await);
        assert!(!stored_passphrase_works(&state, OLD_PASSPHRASE).await);
    }

    #[tokio::test]
    async fn rejects_wrong_old_passphrase() {
        let (state, _dir) = test_support::set_up_test_node(OLD_PASSPHRASE).await;
        let cookie = test_support::log_in_and_get_cookie(&state, OLD_PASSPHRASE).await;

        let body = change_body("wrong horse battery staple", NEW_PASSPHRASE);
        let status = put_passphrase(&state, &body, Some(&cookie)).await;

        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert!(stored_passphrase_works(&state, OLD_PASSPHRASE).await);
    }

    #[tokio::test]
    async fn rejects_short_new_passphrase() {
        let (state, _dir) = test_support::set_up_test_node(OLD_PASSPHRASE).await;
        let cookie = test_support::log_in_and_get_cookie(&state, OLD_PASSPHRASE).await;

        let body = change_body(OLD_PASSPHRASE, "too short");
        let status = put_passphrase(&state, &body, Some(&cookie)).await;

        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(stored_passphrase_works(&state, OLD_PASSPHRASE).await);
    }

    #[tokio::test]
    async fn needs_session_and_changes_nothing_without_it() {
        let (state, _dir) = test_support::set_up_test_node(OLD_PASSPHRASE).await;

        let body = change_body(OLD_PASSPHRASE, NEW_PASSPHRASE);
        let status = put_passphrase(&state, &body, None).await;

        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert!(stored_passphrase_works(&state, OLD_PASSPHRASE).await);
    }
}
