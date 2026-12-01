use chacha20poly1305::{
    XNonce,
    aead::{Aead, Payload},
};
use zeroize::Zeroizing;

use super::{KEY_LEN, KeyUnwrapError, MasterKey, derivation::wrapping_cipher};

const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 24;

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::crypto::MasterKey;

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
}
