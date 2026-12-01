pub mod state;
mod ui;

use axum::{Router, response::Redirect, routing::get};
use tower_http::trace::TraceLayer;

use crate::features::{health, node};
use state::AppState;

pub fn app(state: AppState) -> Router {
    let api_routes = Router::new()
        .merge(health::routes())
        .merge(node::routes(&state));

    Router::new()
        .nest("/api/v1", api_routes)
        .route("/ui", get(|| async { Redirect::permanent("/ui/") }))
        .route("/ui/", get(ui::serve_ui))
        .route("/ui/{*path}", get(ui::serve_ui))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use axum::http::{StatusCode, header};
    use axum::response::Response;

    use super::*;
    use axum::{body::Body, http::Request};
    use http_body_util::BodyExt;
    use sqlx::SqlitePool;

    use crate::{platform::config::Config, test_support};
    use tower::ServiceExt;

    async fn get_ui_page(uri: &str) -> Response {
        get_ui_page_with_pool(test_support::memory_pool().await, uri).await
    }

    async fn get_ui_page_with_pool(pool: SqlitePool, uri: &str) -> Response {
        app(AppState::new(pool, Config::default()))
            .oneshot(Request::get(uri).body(Body::empty()).unwrap())
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn ui_redirects_to_trailing_slash() {
        let response = get_ui_page("/ui").await;
        assert_eq!(response.status(), StatusCode::PERMANENT_REDIRECT);
        assert_eq!(response.headers()[header::LOCATION], "/ui/");
    }

    #[tokio::test]
    async fn unknown_ui_path_serves_index() {
        let index = get_ui_page("/ui/").await;
        let route = get_ui_page("/ui/some/route").await;
        assert_eq!(index.status(), route.status());
        assert_eq!(
            index.into_body().collect().await.unwrap().to_bytes(),
            route.into_body().collect().await.unwrap().to_bytes()
        );
    }
}
