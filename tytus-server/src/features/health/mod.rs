use axum::{Router, extract::State, http::StatusCode, routing::get};

use crate::app::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new().route("/health", get(check_health))
}

async fn check_health(State(state): State<AppState>) -> StatusCode {
    match sqlx::query("SELECT 1").execute(&state.pool).await {
        Ok(_) => StatusCode::OK,
        Err(e) => {
            tracing::error!("health check failed: {e}");
            StatusCode::SERVICE_UNAVAILABLE
        }
    }
}

#[cfg(test)]
mod tests {
    use axum::{body::Body, http::Request, response::Response};
    use sqlx::SqlitePool;
    use tower::ServiceExt;

    use super::*;
    use crate::{app::app, platform::config::Config, test_support};

    async fn get_health(pool: SqlitePool) -> Response {
        let request = Request::get("/api/v1/health").body(Body::empty()).unwrap();
        let state = AppState::new(pool, Config::default());
        app(state).oneshot(request).await.unwrap()
    }

    #[tokio::test]
    async fn returns_200() {
        let response = get_health(test_support::memory_pool().await).await;
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn returns_503_without_database() {
        let pool = test_support::memory_pool().await;
        pool.close().await;
        let response = get_health(pool).await;
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    }
}
