use axum::{
    body::Body,
    http::{Request, StatusCode, header},
    response::Response,
};
use sqlx::{
    SqlitePool,
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
};
use tempfile::TempDir;
use tower::ServiceExt;

use crate::{app::app, config::Config, db, nodes::NodeRecord, state::AppState};

pub async fn memory_pool() -> SqlitePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .idle_timeout(None)
        .max_lifetime(None)
        .connect_with(SqliteConnectOptions::new().in_memory(true))
        .await
        .unwrap();
    db::migrate(&pool).await.unwrap();
    pool
}

pub async fn app_state() -> (AppState, TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let config = Config {
        key_file: dir.path().join("tytus.key"),
        ..Config::default()
    };
    (AppState::new(memory_pool().await, config), dir)
}

pub async fn set_up_test_node(passphrase: &str) -> (AppState, TempDir) {
    let (state, dir) = app_state().await;
    let (node_record, _) = NodeRecord::new("alice".into(), passphrase);
    state.nodes.insert_own_record(&node_record).await.unwrap();
    (state, dir)
}

pub async fn send_request(
    state: &AppState,
    request: axum::http::request::Builder,
    body: &str,
    cookie: Option<&str>,
) -> Response {
    let mut request = request.header(header::CONTENT_TYPE, "application/json");
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    let request = request.body(Body::from(body.to_owned())).unwrap();
    app(state.clone()).oneshot(request).await.unwrap()
}

pub async fn post_json(state: &AppState, uri: &str, body: &str, cookie: Option<&str>) -> Response {
    send_request(state, Request::post(uri), body, cookie).await
}

pub async fn log_in_and_get_cookie(state: &AppState, passphrase: &str) -> String {
    let body = format!(r#"{{"passphrase": "{passphrase}"}}"#);
    let response = post_json(state, "/api/v1/login", &body, None).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let set_cookie = response.headers()[header::SET_COOKIE].to_str().unwrap();
    let name_and_value = set_cookie.split(';').next().unwrap();
    name_and_value.to_owned()
}
