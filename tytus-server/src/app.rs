use axum::{
    Router,
    extract::Path,
    http::{StatusCode, header},
    response::{IntoResponse, Redirect, Response},
    routing::get,
};
use rust_embed::RustEmbed;
use tower_http::trace::TraceLayer;

use crate::{api, state::AppState};

#[derive(RustEmbed)]
#[folder = "../tytus-ui/dist"]
#[allow_missing = true]
struct Ui;

pub fn app(state: AppState) -> Router {
    Router::new()
        .nest("/api/v1", api::router(&state))
        .route("/ui", get(|| async { Redirect::permanent("/ui/") }))
        .route("/ui/", get(ui))
        .route("/ui/{*path}", get(ui))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

async fn ui(path: Option<Path<String>>) -> Response {
    let path = path.map(|Path(path)| path).unwrap_or_default();
    match Ui::get(&path).or_else(|| Ui::get("index.html")) {
        Some(file) => (
            [(header::CONTENT_TYPE, file.metadata.mimetype().to_owned())],
            file.data,
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use http_body_util::BodyExt;
    use sqlx::SqlitePool;

    use crate::{config::Config, test_support};
    use tower::ServiceExt;

    async fn get(uri: &str) -> Response {
        get_with(test_support::memory_pool().await, uri).await
    }

    async fn get_with(pool: SqlitePool, uri: &str) -> Response {
        app(AppState::new(pool, Config::default()))
            .oneshot(Request::get(uri).body(Body::empty()).unwrap())
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn ui_redirects_to_trailing_slash() {
        let response = get("/ui").await;
        assert_eq!(response.status(), StatusCode::PERMANENT_REDIRECT);
        assert_eq!(response.headers()[header::LOCATION], "/ui/");
    }

    #[tokio::test]
    async fn unknown_ui_path_serves_index() {
        let index = get("/ui/").await;
        let route = get("/ui/some/route").await;
        assert_eq!(index.status(), route.status());
        assert_eq!(
            index.into_body().collect().await.unwrap().to_bytes(),
            route.into_body().collect().await.unwrap().to_bytes()
        );
    }
}
