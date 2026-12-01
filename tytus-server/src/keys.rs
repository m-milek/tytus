use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::{
    KeyInit, XChaCha20Poly1305, XNonce,
    aead::{Aead, Payload},
};
use thiserror::Error;
use unicode_normalization::UnicodeNormalization;
use zeroize::Zeroizing;

pub const KEY_LEN: usize = 32;
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 24;

#[derive(Debug, Error)]
pub enum KeyUnwrapError {
    #[error("wrong passphrase")]
    WrongPassphrase,
    #[error("unwrapped master key has {0} bytes, expected {KEY_LEN}")]
    InvalidKeyLength(usize),
}

#[cfg_attr(test, derive(PartialEq))]
pub struct MasterKey(Zeroizing<[u8; KEY_LEN]>);

impl MasterKey {
    pub fn generate() -> Self {
        Self(Zeroizing::new(random_bytes()))
    }

    pub fn from_bytes(bytes: &[u8; KEY_LEN]) -> Self {
        Self(Zeroizing::new(*bytes))
    }

    pub fn as_bytes(&self) -> &[u8; KEY_LEN] {
        &self.0
    }

    pub fn wrap(&self, passphrase: &str, node_id: &[u8]) -> WrappedKey {
        let salt = random_bytes();
        let nonce = random_bytes();
        let cipher = wrapping_cipher(passphrase, &salt);

        let payload = Payload {
            msg: self.0.as_slice(),
            aad: node_id,
        };
        let ciphertext = cipher
            .encrypt(&XNonce::from(nonce), payload)
            .expect("master key fits in one message");

        WrappedKey {
            salt,
            nonce,
            ciphertext,
        }
    }
}

pub struct WrappedKey {
    pub salt: [u8; SALT_LEN],
    pub nonce: [u8; NONCE_LEN],
    pub ciphertext: Vec<u8>,
}

impl WrappedKey {
    pub fn unwrap_master_key(
        &self,
        passphrase: &str,
        node_id: &[u8],
    ) -> Result<MasterKey, KeyUnwrapError> {
        let cipher = wrapping_cipher(passphrase, &self.salt);

        let payload = Payload {
            msg: &self.ciphertext,
            aad: node_id,
        };
        let decrypted = cipher
            .decrypt(&XNonce::from(self.nonce), payload)
            .map_err(|_| KeyUnwrapError::WrongPassphrase)?;
        let plaintext = Zeroizing::new(decrypted);
        if plaintext.len() != KEY_LEN {
            return Err(KeyUnwrapError::InvalidKeyLength(plaintext.len()));
        }

        let mut key = Zeroizing::new([0u8; KEY_LEN]);
        key.copy_from_slice(&plaintext);
        Ok(MasterKey(key))
    }
}

fn wrapping_cipher(passphrase: &str, salt: &[u8]) -> XChaCha20Poly1305 {
    let key = derive_wrapping_key(passphrase, salt);
    XChaCha20Poly1305::new_from_slice(key.as_slice()).expect("key has the cipher key length")
}

fn derive_wrapping_key(passphrase: &str, salt: &[u8]) -> Zeroizing<[u8; KEY_LEN]> {
    let normalized_passphrase = normalize_passphrase(passphrase);
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, argon2_params());
    let mut key = Zeroizing::new([0u8; KEY_LEN]);
    argon2
        .hash_password_into(normalized_passphrase.as_bytes(), salt, key.as_mut_slice())
        .expect("valid Argon2 input");
    key
}

pub fn normalize_passphrase(passphrase: &str) -> Zeroizing<String> {
    let mut normalized_passphrase = Zeroizing::new(String::with_capacity(passphrase.len() * 3));
    normalized_passphrase.extend(passphrase.nfc());
    normalized_passphrase
}

fn argon2_params() -> Params {
    Params::new(
        128 * 1024, // m_cost in KiB
        3,          // t_cost
        1,          // p_cost
        Some(KEY_LEN),
    )
    .expect("valid Argon2 params")
}

fn random_bytes<const N: usize>() -> [u8; N] {
    let mut bytes = [0u8; N];
    getrandom::fill(&mut bytes).expect("OS random source");
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    const NODE_ID: &[u8] = b"node-1";

    #[test]
    fn unwraps_with_same_passphrase() {
        let master_key = MasterKey::generate();
        let wrapped = master_key.wrap("correct horse", NODE_ID);
        let unwrapped = wrapped.unwrap_master_key("correct horse", NODE_ID).unwrap();
        assert_eq!(*unwrapped.0, *master_key.0);
    }

    #[test]
    fn rejects_wrong_passphrase() {
        let wrapped = MasterKey::generate().wrap("correct horse", NODE_ID);
        let result = wrapped.unwrap_master_key("wrong horse", NODE_ID);
        assert!(matches!(result, Err(KeyUnwrapError::WrongPassphrase)));
    }

    #[test]
    fn rejects_other_node_id() {
        let wrapped = MasterKey::generate().wrap("correct horse", NODE_ID);
        let result = wrapped.unwrap_master_key("correct horse", b"node-2");
        assert!(matches!(result, Err(KeyUnwrapError::WrongPassphrase)));
    }

    #[test]
    fn unwraps_with_other_unicode_form_of_passphrase() {
        let composed_passphrase =
            "za\u{017C}\u{00F3}\u{0142}\u{0107} g\u{0119}\u{015B}l\u{0105} ja\u{017A}\u{0144}";
        let decomposed_passphrase = "zaz\u{0307}o\u{0301}\u{0142}c\u{0301} ge\u{0328}s\u{0301}la\u{0328} jaz\u{0301}n\u{0301}";
        assert_ne!(composed_passphrase, decomposed_passphrase);

        let master_key = MasterKey::generate();
        let wrapped = master_key.wrap(composed_passphrase, NODE_ID);
        let unwrapped = wrapped
            .unwrap_master_key(decomposed_passphrase, NODE_ID)
            .unwrap();
        assert_eq!(*unwrapped.0, *master_key.0);
    }

    #[test]
    fn uses_new_salt_and_nonce_for_each_wrap() {
        let master_key = MasterKey::generate();
        let first_wrapped_key = master_key.wrap("correct horse", NODE_ID);
        let second_wrapped_key = master_key.wrap("correct horse", NODE_ID);
        assert_ne!(first_wrapped_key.salt, second_wrapped_key.salt);
        assert_ne!(first_wrapped_key.nonce, second_wrapped_key.nonce);
    }
}
