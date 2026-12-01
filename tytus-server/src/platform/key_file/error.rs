use std::{io, path::PathBuf};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum KeyFileError {
    #[error("cannot access key file {path}: {source}")]
    Io { path: PathBuf, source: io::Error },
    #[error("key file {0} has an invalid format")]
    InvalidFormat(PathBuf),
}
