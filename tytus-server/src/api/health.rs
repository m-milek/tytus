use axum::{extract::State, http::StatusCode};

use crate::state::AppState;

pub async fn health(State(state): State<AppState>) -> StatusCode {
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
    use crate::{app::app, db};

    async fn get_health(pool: SqlitePool) -> Response {
        let request = Request::get("/api/v1/health").body(Body::empty()).unwrap();
        let state = AppState::new(pool, "unused.key".into());
        app(state).oneshot(request).await.unwrap()
    }

    #[tokio::test]
    async fn returns_200() {
        let response = get_health(db::memory().await).await;
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn returns_503_without_database() {
        let pool = db::memory().await;
        pool.close().await;
        let response = get_health(pool).await;
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    }
}
