use axum::{
    body::Body,
    http::{Request, header},
    response::Response,
};
use axum_extra::extract::cookie::{Cookie, SameSite};
use http_body_util::BodyExt;
use tower::ServiceExt;

use super::*;
use crate::{app::app, test_support};

const PASSPHRASE: &str = "correct horse battery staple";
const NEW_PASSPHRASE: &str = "another long passphrase";

fn login_body(passphrase: &str) -> String {
    format!(r#"{{"passphrase": "{passphrase}"}}"#)
}

fn session_token(response: &Response) -> String {
    let set_cookie = response.headers()[header::SET_COOKIE].to_str().unwrap();
    let session_cookie = Cookie::parse(set_cookie.to_owned()).unwrap();
    assert_eq!(session_cookie.name(), auth::SESSION_COOKIE);
    assert_eq!(session_cookie.http_only(), Some(true));
    assert_eq!(session_cookie.same_site(), Some(SameSite::Strict));
    session_cookie.value().to_owned()
}

async fn get_setup_status_body(state: &AppState) -> String {
    let request = Request::get("/api/v1/setup").body(Body::empty()).unwrap();
    let response = app(state.clone()).oneshot(request).await.unwrap();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(body.to_vec()).unwrap()
}

async fn get_session_status(state: &AppState, cookie: Option<&str>) -> StatusCode {
    let mut request = Request::get("/api/v1/session");
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    let request = request.body(Body::empty()).unwrap();
    app(state.clone()).oneshot(request).await.unwrap().status()
}

#[tokio::test]
async fn setup_returns_201_then_409() {
    let (state, _dir) = test_support::app_state().await;
    let first_body = r#"{"name": "alice", "passphrase": "correct horse battery staple"}"#;
    let second_body = r#"{"name": "bob", "passphrase": "another long passphrase"}"#;

    let first = test_support::post_json(&state, "/api/v1/setup", first_body, None).await;
    let second = test_support::post_json(&state, "/api/v1/setup", second_body, None).await;

    assert_eq!(first.status(), StatusCode::CREATED);
    assert_eq!(second.status(), StatusCode::CONFLICT);
}

#[tokio::test]
async fn setup_status_changes_after_setup() {
    let (state, _dir) = test_support::app_state().await;
    let setup_body = r#"{"name": "alice", "passphrase": "correct horse battery staple"}"#;

    let before = get_setup_status_body(&state).await;
    test_support::post_json(&state, "/api/v1/setup", setup_body, None).await;
    let after = get_setup_status_body(&state).await;

    assert_eq!(before, r#"{"is_set_up":false}"#);
    assert_eq!(after, r#"{"is_set_up":true}"#);
}

#[tokio::test]
async fn setup_returns_400_for_invalid_name() {
    let (state, _dir) = test_support::app_state().await;
    let body = r#"{"name": "alice smith", "passphrase": "correct horse battery staple"}"#;

    let response = test_support::post_json(&state, "/api/v1/setup", body, None).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn login_sets_session_cookie() {
    let (state, _dir) = test_support::set_up_test_node(PASSPHRASE).await;

    let response =
        test_support::post_json(&state, "/api/v1/login", &login_body(PASSPHRASE), None).await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert!(state.sessions.is_valid(&session_token(&response)));
}

#[tokio::test]
async fn login_returns_401_without_cookie_for_wrong_passphrase() {
    let (state, _dir) = test_support::set_up_test_node(PASSPHRASE).await;
    let body = login_body("wrong horse battery staple");

    let response = test_support::post_json(&state, "/api/v1/login", &body, None).await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert!(!response.headers().contains_key(header::SET_COOKIE));
}

#[tokio::test]
async fn logout_ends_session() {
    let (state, _dir) = test_support::set_up_test_node(PASSPHRASE).await;
    let cookie = test_support::log_in_and_get_cookie(&state, PASSPHRASE).await;

    let response = test_support::post_json(&state, "/api/v1/logout", "", Some(&cookie)).await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let status = get_session_status(&state, Some(&cookie)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn protected_route_needs_session() {
    let (state, _dir) = test_support::set_up_test_node(PASSPHRASE).await;
    let status = get_session_status(&state, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn protected_route_rejects_unknown_session() {
    let (state, _dir) = test_support::set_up_test_node(PASSPHRASE).await;
    let cookie = format!("{}=not-a-session", auth::SESSION_COOKIE);
    let status = get_session_status(&state, Some(&cookie)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn protected_route_accepts_session() {
    let (state, _dir) = test_support::set_up_test_node(PASSPHRASE).await;
    let cookie = test_support::log_in_and_get_cookie(&state, PASSPHRASE).await;
    let status = get_session_status(&state, Some(&cookie)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn change_passphrase_returns_204_with_session() {
    let (state, _dir) = test_support::set_up_test_node(PASSPHRASE).await;
    let cookie = test_support::log_in_and_get_cookie(&state, PASSPHRASE).await;
    let body =
        format!(r#"{{"old_passphrase": "{PASSPHRASE}", "new_passphrase": "{NEW_PASSPHRASE}"}}"#);

    let request = Request::put("/api/v1/passphrase");
    let response = test_support::send_request(&state, request, &body, Some(&cookie)).await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn change_passphrase_needs_session_and_changes_nothing_without_it() {
    let (state, _dir) = test_support::set_up_test_node(PASSPHRASE).await;
    let body =
        format!(r#"{{"old_passphrase": "{PASSPHRASE}", "new_passphrase": "{NEW_PASSPHRASE}"}}"#);

    let request = Request::put("/api/v1/passphrase");
    let response = test_support::send_request(&state, request, &body, None).await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    test_support::log_in_and_get_cookie(&state, PASSPHRASE).await;
}
