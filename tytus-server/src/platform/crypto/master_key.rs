use chacha20poly1305::{
    XNonce,
    aead::{Aead, Payload},
};
use zeroize::Zeroizing;

use super::{WrappedKey, derivation::wrapping_cipher, random::random_bytes};

pub const KEY_LEN: usize = 32;

#[cfg_attr(test, derive(PartialEq))]
pub struct MasterKey(pub(super) Zeroizing<[u8; KEY_LEN]>);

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

#[cfg(test)]
mod tests {
    use super::*;

    const NODE_ID: &[u8] = b"node-1";

    #[test]
    fn uses_new_salt_and_nonce_for_each_wrap() {
        let master_key = MasterKey::generate();
        let first_wrapped_key = master_key.wrap("correct horse", NODE_ID);
        let second_wrapped_key = master_key.wrap("correct horse", NODE_ID);
        assert_ne!(first_wrapped_key.salt, second_wrapped_key.salt);
        assert_ne!(first_wrapped_key.nonce, second_wrapped_key.nonce);
    }
}
