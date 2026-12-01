use std::{
    path::PathBuf,
    sync::{Arc, RwLock},
};

use sqlx::SqlitePool;
use thiserror::Error;
use tokio::sync::{OwnedSemaphorePermit, Semaphore, TryAcquireError};
use uuid::Uuid;

use crate::{
    config::Config,
    key_file::{self, KeyFileError},
    keys::MasterKey,
    nodes::{NodeRepository, RepositoryError},
    sessions::Sessions,
};

#[derive(Debug, Error)]
pub enum LoadKeyError {
    #[error(transparent)]
    KeyFile(#[from] KeyFileError),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
    #[error("key file {0} exists, but the node is not set up")]
    NotSetUp(PathBuf),
    #[error("key file {0} belongs to another node")]
    OtherNode(PathBuf),
}

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub nodes: NodeRepository,
    pub sessions: Sessions,
    pub argon2_permits: Arc<Semaphore>,
    pub config: Arc<Config>,
    master_key: Arc<RwLock<Option<MasterKey>>>,
}

impl AppState {
    pub fn new(pool: SqlitePool, config: Config) -> Self {
        Self {
            nodes: NodeRepository::new(pool.clone()),
            pool,
            sessions: Sessions::default(),
            argon2_permits: Arc::new(Semaphore::new(1)),
            config: Arc::new(config),
            master_key: Arc::default(),
        }
    }

    pub fn try_argon2_permit(&self) -> Result<OwnedSemaphorePermit, TryAcquireError> {
        self.argon2_permits.clone().try_acquire_owned()
    }

    pub async fn load_key_file(&self) -> Result<(), LoadKeyError> {
        let Some((node_id, master_key)) = key_file::read(&self.config.key_file)? else {
            return Ok(());
        };

        match self.nodes.find_own_record().await? {
            None => Err(LoadKeyError::NotSetUp(self.config.key_file.clone())),
            Some(node_record) if node_record.id != node_id => {
                Err(LoadKeyError::OtherNode(self.config.key_file.clone()))
            }
            Some(_) => {
                self.set_master_key(master_key);
                Ok(())
            }
        }
    }

    pub async fn store_master_key(
        &self,
        node_id: Uuid,
        master_key: MasterKey,
    ) -> Result<(), KeyFileError> {
        let key_file_path = self.config.key_file.clone();
        let master_key = tokio::task::spawn_blocking(move || {
            key_file::write(&key_file_path, node_id, &master_key).map(|()| master_key)
        })
        .await
        .expect("key file task panicked")?;

        self.set_master_key(master_key);
        Ok(())
    }

    fn set_master_key(&self, master_key: MasterKey) {
        *self.master_key.write().expect("master key lock") = Some(master_key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{nodes::NodeRecord, test_support};

    #[tokio::test]
    async fn loads_key_file_of_own_node() {
        let (state, _dir) = test_support::app_state().await;
        let (node_record, master_key) = NodeRecord::new("alice".into(), "correct horse battery");
        state.nodes.insert_own_record(&node_record).await.unwrap();
        key_file::write(&state.config.key_file, node_record.id, &master_key).unwrap();

        state.load_key_file().await.unwrap();
        assert!(state.master_key.read().unwrap().is_some());
    }

    #[tokio::test]
    async fn starts_locked_without_key_file() {
        let (state, _dir) = test_support::app_state().await;
        state.load_key_file().await.unwrap();
        assert!(state.master_key.read().unwrap().is_none());
    }

    #[tokio::test]
    async fn rejects_key_file_of_other_node() {
        let (state, _dir) = test_support::app_state().await;
        let (node_record, _) = NodeRecord::new("alice".into(), "correct horse battery");
        state.nodes.insert_own_record(&node_record).await.unwrap();
        key_file::write(
            &state.config.key_file,
            Uuid::new_v4(),
            &MasterKey::generate(),
        )
        .unwrap();

        let result = state.load_key_file().await;
        assert!(matches!(result, Err(LoadKeyError::OtherNode(_))));
    }

    #[tokio::test]
    async fn rejects_key_file_without_setup() {
        let (state, _dir) = test_support::app_state().await;
        key_file::write(
            &state.config.key_file,
            Uuid::new_v4(),
            &MasterKey::generate(),
        )
        .unwrap();

        let result = state.load_key_file().await;
        assert!(matches!(result, Err(LoadKeyError::NotSetUp(_))));
    }
}
