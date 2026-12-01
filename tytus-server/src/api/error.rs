use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use thiserror::Error;
use tokio::{sync::TryAcquireError, task::JoinError};

use crate::{key_file::KeyFileError, keys::KeyUnwrapError, nodes::RepositoryError};

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("{0}")]
    BadRequest(&'static str),
    #[error("the node is not set up")]
    NotSetUp,
    #[error("not logged in")]
    NotLoggedIn,
    #[error("another passphrase check is running")]
    Busy,
    #[error(transparent)]
    Key(#[from] KeyUnwrapError),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
    #[error(transparent)]
    KeyFile(#[from] KeyFileError),
    #[error("background task failed: {0}")]
    Task(#[from] JoinError),
}

impl From<TryAcquireError> for ApiError {
    fn from(_: TryAcquireError) -> Self {
        ApiError::Busy
    }
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match &self {
            ApiError::BadRequest(_) => StatusCode::BAD_REQUEST,
            ApiError::NotLoggedIn | ApiError::Key(KeyUnwrapError::WrongPassphrase) => {
                StatusCode::UNAUTHORIZED
            }
            ApiError::NotSetUp | ApiError::Repository(RepositoryError::AlreadyExists) => {
                StatusCode::CONFLICT
            }
            ApiError::Busy => StatusCode::TOO_MANY_REQUESTS,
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
