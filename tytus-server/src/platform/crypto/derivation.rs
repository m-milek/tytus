use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::{KeyInit, XChaCha20Poly1305};
use unicode_normalization::UnicodeNormalization;
use zeroize::Zeroizing;

use super::KEY_LEN;

pub fn normalize_passphrase(passphrase: &str) -> Zeroizing<String> {
    let mut normalized_passphrase = Zeroizing::new(String::with_capacity(passphrase.len() * 3));
    normalized_passphrase.extend(passphrase.nfc());
    normalized_passphrase
}

pub(super) fn wrapping_cipher(passphrase: &str, salt: &[u8]) -> XChaCha20Poly1305 {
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

fn argon2_params() -> Params {
    Params::new(
        128 * 1024, // m_cost in KiB
        3,          // t_cost
        1,          // p_cost
        Some(KEY_LEN),
    )
    .expect("valid Argon2 params")
}
