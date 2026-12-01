use std::path::PathBuf;

use thiserror::Error;
use tokio::{sync::TryAcquireError, task::JoinError};
use uuid::Uuid;

use crate::platform::{crypto::KeyUnwrapError, key_file::KeyFileError};

#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("the node record already exists")]
    AlreadyExists,
    #[error("node {0} does not exist")]
    NotFound(Uuid),
    #[error("node record has an invalid {0}")]
    InvalidRecord(&'static str),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

#[derive(Debug, Error)]
pub enum NodeError {
    #[error("{0}")]
    Invalid(&'static str),
    #[error("the node is not set up")]
    NotSetUp,
    #[error("the node record already exists")]
    AlreadyExists,
    #[error("wrong passphrase")]
    WrongPassphrase,
    #[error("another passphrase check is running")]
    Busy,
    #[error("key file {0} exists, but the node is not set up")]
    KeyFileWithoutSetup(PathBuf),
    #[error("key file {0} belongs to another node")]
    KeyFileOfOtherNode(PathBuf),
    #[error(transparent)]
    Key(KeyUnwrapError),
    #[error(transparent)]
    Repository(RepositoryError),
    #[error(transparent)]
    KeyFile(#[from] KeyFileError),
    #[error("background task failed: {0}")]
    Task(#[from] JoinError),
}

impl From<KeyUnwrapError> for NodeError {
    fn from(error: KeyUnwrapError) -> Self {
        match error {
            KeyUnwrapError::WrongPassphrase => NodeError::WrongPassphrase,
            other => NodeError::Key(other),
        }
    }
}

impl From<RepositoryError> for NodeError {
    fn from(error: RepositoryError) -> Self {
        match error {
            RepositoryError::AlreadyExists => NodeError::AlreadyExists,
            other => NodeError::Repository(other),
        }
    }
}

impl From<TryAcquireError> for NodeError {
    fn from(_: TryAcquireError) -> Self {
        NodeError::Busy
    }
}
