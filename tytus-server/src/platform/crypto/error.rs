use thiserror::Error;

use super::KEY_LEN;

#[derive(Debug, Error)]
pub enum KeyUnwrapError {
    #[error("wrong passphrase")]
    WrongPassphrase,
    #[error("unwrapped master key has {0} bytes, expected {KEY_LEN}")]
    InvalidKeyLength(usize),
}
