use uuid::Uuid;

use crate::platform::crypto::{KeyUnwrapError, MasterKey, WrappedKey};

pub struct NodeRecord {
    pub id: Uuid,
    pub name: String,
    pub wrapped_key: WrappedKey,
}

impl NodeRecord {
    pub fn new(name: String, passphrase: &str) -> (Self, MasterKey) {
        let id = Uuid::new_v4();
        let master_key = MasterKey::generate();
        let wrapped_key = master_key.wrap(passphrase, id.as_bytes());
        let node_record = Self {
            id,
            name,
            wrapped_key,
        };
        (node_record, master_key)
    }

    pub fn unwrap_master_key(&self, passphrase: &str) -> Result<MasterKey, KeyUnwrapError> {
        self.wrapped_key
            .unwrap_master_key(passphrase, self.id.as_bytes())
    }

    pub fn change_passphrase(
        &mut self,
        old_passphrase: &str,
        new_passphrase: &str,
    ) -> Result<(), KeyUnwrapError> {
        let master_key = self.unwrap_master_key(old_passphrase)?;
        let new_wrapped_key = master_key.wrap(new_passphrase, self.id.as_bytes());
        self.wrapped_key = new_wrapped_key;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passphrase_change_keeps_master_key() {
        let (mut node_record, master_key) = NodeRecord::new("alice".into(), "correct horse");
        node_record
            .change_passphrase("correct horse", "battery staple")
            .unwrap();

        let unwrapped = node_record.unwrap_master_key("battery staple").unwrap();
        assert!(unwrapped == master_key);
        assert!(node_record.unwrap_master_key("correct horse").is_err());
    }

    #[test]
    fn passphrase_change_needs_old_passphrase() {
        let (mut node_record, _) = NodeRecord::new("alice".into(), "correct horse");
        let result = node_record.change_passphrase("wrong horse", "battery staple");
        assert!(matches!(result, Err(KeyUnwrapError::WrongPassphrase)));
    }
}
