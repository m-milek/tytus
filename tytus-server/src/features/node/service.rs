use std::{
    path::PathBuf,
    sync::{Arc, RwLock},
};

use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use uuid::Uuid;
use zeroize::Zeroizing;

use super::{
    NodeError, NodeRecord, NodeRepository,
    validation::{validate_name, validate_passphrase},
};
use crate::platform::{crypto::MasterKey, key_file};

#[derive(Clone)]
pub struct NodeService {
    node_repository: NodeRepository,
    argon2_permits: Arc<Semaphore>,
    key_file_path: PathBuf,
    master_key: Arc<RwLock<Option<MasterKey>>>,
}

impl NodeService {
    pub fn new(node_repository: NodeRepository, key_file_path: PathBuf) -> Self {
        Self {
            node_repository,
            argon2_permits: Arc::new(Semaphore::new(1)),
            key_file_path,
            master_key: Arc::default(),
        }
    }

    pub async fn is_set_up(&self) -> Result<bool, NodeError> {
        Ok(self.node_repository.find_own_record().await?.is_some())
    }

    pub async fn set_up(
        &self,
        name: String,
        passphrase: Zeroizing<String>,
    ) -> Result<(), NodeError> {
        validate_name(&name)?;
        validate_passphrase(&passphrase)?;
        if self.node_repository.find_own_record().await?.is_some() {
            return Err(NodeError::AlreadyExists);
        }

        let argon2_permit = self.try_argon2_permit()?;
        let (node_record, master_key) = tokio::task::spawn_blocking(move || {
            let _argon2_permit = argon2_permit;
            NodeRecord::new(name, &passphrase)
        })
        .await?;

        self.node_repository.insert_own_record(&node_record).await?;
        self.store_master_key(node_record.id, master_key).await
    }

    pub async fn log_in(&self, passphrase: Zeroizing<String>) -> Result<(), NodeError> {
        let argon2_permit = self.try_argon2_permit()?;
        let node_record = self.find_own_record().await?;
        let node_id = node_record.id;

        let master_key = tokio::task::spawn_blocking(move || {
            let _argon2_permit = argon2_permit;
            node_record.unwrap_master_key(&passphrase)
        })
        .await??;

        self.store_master_key(node_id, master_key).await
    }

    pub async fn change_passphrase(
        &self,
        old_passphrase: Zeroizing<String>,
        new_passphrase: Zeroizing<String>,
    ) -> Result<(), NodeError> {
        validate_passphrase(&new_passphrase)?;
        let argon2_permit = self.try_argon2_permit()?;
        let node_record = self.find_own_record().await?;

        let changed_node_record = tokio::task::spawn_blocking(move || {
            let _argon2_permit = argon2_permit;
            let mut node_record = node_record;
            node_record
                .change_passphrase(&old_passphrase, &new_passphrase)
                .map(|()| node_record)
        })
        .await??;

        self.node_repository.update(&changed_node_record).await?;
        Ok(())
    }

    pub async fn load_key_file(&self) -> Result<(), NodeError> {
        let Some((node_id, master_key)) = key_file::read(&self.key_file_path)? else {
            return Ok(());
        };

        match self.node_repository.find_own_record().await? {
            None => Err(NodeError::KeyFileWithoutSetup(self.key_file_path.clone())),
            Some(node_record) if node_record.id != node_id => {
                Err(NodeError::KeyFileOfOtherNode(self.key_file_path.clone()))
            }
            Some(_) => {
                self.set_master_key(master_key);
                Ok(())
            }
        }
    }

    fn try_argon2_permit(&self) -> Result<OwnedSemaphorePermit, NodeError> {
        Ok(self.argon2_permits.clone().try_acquire_owned()?)
    }

    async fn find_own_record(&self) -> Result<NodeRecord, NodeError> {
        self.node_repository
            .find_own_record()
            .await?
            .ok_or(NodeError::NotSetUp)
    }

    async fn store_master_key(
        &self,
        node_id: Uuid,
        master_key: MasterKey,
    ) -> Result<(), NodeError> {
        let key_file_path = self.key_file_path.clone();
        let master_key = tokio::task::spawn_blocking(move || {
            key_file::write(&key_file_path, node_id, &master_key).map(|()| master_key)
        })
        .await??;

        self.set_master_key(master_key);
        Ok(())
    }

    fn set_master_key(&self, master_key: MasterKey) {
        *self.master_key.write().expect("master key lock") = Some(master_key);
    }
}

#[cfg(test)]
mod tests;
