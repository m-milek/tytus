use axum::{
    Json,
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::Response,
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use serde::Deserialize;
use zeroize::Zeroizing;

use super::error::ApiError;
use crate::{sessions, state::AppState};

pub const SESSION_COOKIE: &str = "tytus_session";

#[derive(Deserialize)]
pub struct LoginRequest {
    passphrase: Zeroizing<String>,
}

pub async fn login(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(request): Json<LoginRequest>,
) -> Result<(CookieJar, StatusCode), ApiError> {
    let argon2_permit = state
        .argon2_permits
        .clone()
        .try_acquire_owned()
        .map_err(|_| ApiError::Busy)?;
    let node_record = state.nodes.own().await?.ok_or(ApiError::NotSetUp)?;
    let node_id = node_record.id;

    let master_key = tokio::task::spawn_blocking(move || {
        let _argon2_permit = argon2_permit;
        node_record.unwrap_master_key(&request.passphrase)
    })
    .await??;

    state.unlock(node_id, master_key).await?;
    let new_session_cookie = session_cookie(state.sessions.create(), state.config.secure_cookies);
    Ok((jar.add(new_session_cookie), StatusCode::NO_CONTENT))
}

pub async fn logout(State(state): State<AppState>, jar: CookieJar) -> (CookieJar, StatusCode) {
    if let Some(cookie) = jar.get(SESSION_COOKIE) {
        state.sessions.remove(cookie.value());
    }
    let removal_cookie = Cookie::build(SESSION_COOKIE).path("/");
    (jar.remove(removal_cookie), StatusCode::NO_CONTENT)
}

pub async fn require_session(
    State(state): State<AppState>,
    jar: CookieJar,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let has_session = jar
        .get(SESSION_COOKIE)
        .is_some_and(|session_cookie| state.sessions.is_valid(session_cookie.value()));
    if !has_session {
        return Err(ApiError::NotLoggedIn);
    }
    Ok(next.run(request).await)
}

fn session_cookie(token: String, secure: bool) -> Cookie<'static> {
    let max_age = time::Duration::seconds(sessions::LIFETIME.as_secs() as i64);
    Cookie::build((SESSION_COOKIE, token))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Strict)
        .secure(secure)
        .max_age(max_age)
        .build()
}

#[cfg(test)]
mod tests {
    use axum::{
        body::Body,
        http::{Request, header},
        response::Response,
    };
    use tempfile::TempDir;
    use tower::ServiceExt;

    use super::*;
    use crate::{app::app, nodes::NodeRecord, test_support};

    const PASSPHRASE: &str = "correct horse battery staple";

    async fn set_up_state() -> (AppState, TempDir) {
        let (state, dir) = test_support::app_state().await;
        let (node_record, _) = NodeRecord::new("alice".into(), PASSPHRASE);
        state.nodes.insert_own(&node_record).await.unwrap();
        (state, dir)
    }

    async fn post(state: &AppState, uri: &str, body: &str, cookie: Option<&str>) -> Response {
        let mut request = Request::post(uri).header(header::CONTENT_TYPE, "application/json");
        if let Some(cookie) = cookie {
            request = request.header(header::COOKIE, cookie);
        }
        let request = request.body(Body::from(body.to_owned())).unwrap();
        app(state.clone()).oneshot(request).await.unwrap()
    }

    fn login_body(passphrase: &str) -> String {
        format!(r#"{{"passphrase": "{passphrase}"}}"#)
    }

    fn session_token(response: &Response) -> String {
        let set_cookie = response.headers()[header::SET_COOKIE].to_str().unwrap();
        let cookie = Cookie::parse(set_cookie.to_owned()).unwrap();
        assert_eq!(cookie.name(), SESSION_COOKIE);
        assert_eq!(cookie.http_only(), Some(true));
        assert_eq!(cookie.same_site(), Some(SameSite::Strict));
        cookie.value().to_owned()
    }

    #[tokio::test]
    async fn login_sets_session_cookie() {
        let (state, dir) = set_up_state().await;

        let response = post(&state, "/api/v1/login", &login_body(PASSPHRASE), None).await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);

        let token = session_token(&response);
        assert!(state.sessions.is_valid(&token));
        assert!(dir.path().join("tytus.key").exists());
    }

    #[tokio::test]
    async fn login_rejects_wrong_passphrase() {
        let (state, _dir) = set_up_state().await;
        let body = login_body("wrong horse battery staple");

        let response = post(&state, "/api/v1/login", &body, None).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert!(!response.headers().contains_key(header::SET_COOKIE));
    }

    #[tokio::test]
    async fn login_needs_setup() {
        let (state, _dir) = test_support::app_state().await;

        let response = post(&state, "/api/v1/login", &login_body(PASSPHRASE), None).await;
        assert_eq!(response.status(), StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn login_is_busy_during_other_check() {
        let (state, _dir) = set_up_state().await;
        let _argon2_permit = state.argon2_permits.clone().try_acquire_owned().unwrap();

        let response = post(&state, "/api/v1/login", &login_body(PASSPHRASE), None).await;
        assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
    }

    #[tokio::test]
    async fn logout_ends_session() {
        let (state, _dir) = set_up_state().await;
        let login = post(&state, "/api/v1/login", &login_body(PASSPHRASE), None).await;
        let token = session_token(&login);

        let cookie = format!("{SESSION_COOKIE}={token}");
        let response = post(&state, "/api/v1/logout", "", Some(&cookie)).await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert!(!state.sessions.is_valid(&token));
    }

    async fn get_session(state: &AppState, cookie: Option<&str>) -> StatusCode {
        let mut request = Request::get("/api/v1/session");
        if let Some(cookie) = cookie {
            request = request.header(header::COOKIE, cookie);
        }
        let request = request.body(Body::empty()).unwrap();
        app(state.clone()).oneshot(request).await.unwrap().status()
    }

    #[tokio::test]
    async fn protected_route_needs_session() {
        let (state, _dir) = set_up_state().await;
        assert_eq!(get_session(&state, None).await, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn protected_route_rejects_unknown_session() {
        let (state, _dir) = set_up_state().await;
        let cookie = format!("{SESSION_COOKIE}=not-a-session");
        let status = get_session(&state, Some(&cookie)).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn protected_route_accepts_session() {
        let (state, _dir) = set_up_state().await;
        let login = post(&state, "/api/v1/login", &login_body(PASSPHRASE), None).await;
        let cookie = format!("{SESSION_COOKIE}={}", session_token(&login));

        let status = get_session(&state, Some(&cookie)).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }

    #[tokio::test]
    async fn logout_closes_protected_route() {
        let (state, _dir) = set_up_state().await;
        let login = post(&state, "/api/v1/login", &login_body(PASSPHRASE), None).await;
        let cookie = format!("{SESSION_COOKIE}={}", session_token(&login));
        post(&state, "/api/v1/logout", "", Some(&cookie)).await;

        let status = get_session(&state, Some(&cookie)).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
}
