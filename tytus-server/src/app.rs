use axum::{
    Router,
    extract::{Path, State},
    http::{StatusCode, header},
    response::{IntoResponse, Redirect, Response},
    routing::get,
};
use rust_embed::RustEmbed;
use sqlx::SqlitePool;
use tower_http::trace::TraceLayer;

#[derive(RustEmbed)]
#[folder = "../tytus-ui/dist"]
#[allow_missing = true]
struct Ui;

pub fn app(pool: SqlitePool) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/ui", get(|| async { Redirect::permanent("/ui/") }))
        .route("/ui/", get(ui))
        .route("/ui/{*path}", get(ui))
        .layer(TraceLayer::new_for_http())
        .with_state(pool)
}

async fn health(State(pool): State<SqlitePool>) -> StatusCode {
    match sqlx::query("SELECT 1").execute(&pool).await {
        Ok(_) => StatusCode::OK,
        Err(e) => {
            tracing::error!("health check failed: {e}");
            StatusCode::SERVICE_UNAVAILABLE
        }
    }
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
    use tower::ServiceExt;

    async fn get(uri: &str) -> Response {
        get_with(crate::db::memory().await, uri).await
    }

    async fn get_with(pool: SqlitePool, uri: &str) -> Response {
        app(pool)
            .oneshot(Request::get(uri).body(Body::empty()).unwrap())
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn health_returns_200() {
        assert_eq!(get("/health").await.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn health_returns_503_without_database() {
        let pool = crate::db::memory().await;
        pool.close().await;
        assert_eq!(
            get_with(pool, "/health").await.status(),
            StatusCode::SERVICE_UNAVAILABLE
        );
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
