use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use thiserror::Error;

use crate::features::node::NodeError;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("not logged in")]
    NotLoggedIn,
    #[error(transparent)]
    Node(#[from] NodeError),
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match &self {
            ApiError::Node(NodeError::Invalid(_)) => StatusCode::BAD_REQUEST,
            ApiError::NotLoggedIn | ApiError::Node(NodeError::WrongPassphrase) => {
                StatusCode::UNAUTHORIZED
            }
            ApiError::Node(NodeError::NotSetUp | NodeError::AlreadyExists) => StatusCode::CONFLICT,
            ApiError::Node(NodeError::Busy) => StatusCode::TOO_MANY_REQUESTS,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };

        let error = if status == StatusCode::INTERNAL_SERVER_ERROR {
            tracing::error!("{self}");
            "internal error".to_owned()
        } else {
            self.to_string()
        };
        (status, Json(ErrorBody { error })).into_response()
    }
}
