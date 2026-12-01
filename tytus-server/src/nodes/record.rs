use uuid::Uuid;

use crate::keys::{KeyUnwrapError, MasterKey, WrappedKey};

pub struct NodeRecord {
    pub id: Uuid,
    pub name: String,
    pub wrapped_key: WrappedKey,
}

impl NodeRecord {
    pub fn new(name: String, passphrase: &str) -> (Self, MasterKey) {
        let id = Uuid::new_v4();
        let master = MasterKey::generate();
        let wrapped_key = master.wrap(passphrase, id.as_bytes());
        let record = Self {
            id,
            name,
            wrapped_key,
        };
        (record, master)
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
        let (mut record, master) = NodeRecord::new("alice".into(), "correct horse");
        record
            .change_passphrase("correct horse", "battery staple")
            .unwrap();

        let unwrapped = record.unwrap_master_key("battery staple").unwrap();
        assert!(unwrapped == master);
        assert!(record.unwrap_master_key("correct horse").is_err());
    }

    #[test]
    fn passphrase_change_needs_old_passphrase() {
        let (mut record, _) = NodeRecord::new("alice".into(), "correct horse");
        let result = record.change_passphrase("wrong horse", "battery staple");
        assert!(matches!(result, Err(KeyUnwrapError::WrongPassphrase)));
    }
}
