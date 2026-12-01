use std::{
    path::PathBuf,
    sync::{Arc, RwLock},
};

use thiserror::Error;
use tokio::{
    sync::{OwnedSemaphorePermit, Semaphore, TryAcquireError},
    task::JoinError,
};
use uuid::Uuid;
use zeroize::Zeroizing;

use super::{
    NodeRecord, NodeRepository, RepositoryError,
    validation::{validate_name, validate_passphrase},
};
use crate::platform::{
    crypto::{KeyUnwrapError, MasterKey},
    key_file::{self, KeyFileError},
};

#[derive(Debug, Error)]
pub enum NodeError {
    #[error("{0}")]
    Invalid(&'static str),
    #[error("the node is not set up")]
    NotSetUp,
    #[error("the node record already exists")]
    AlreadyExists,
    #[error("wrong passphrase")]
    WrongPassphrase,
    #[error("another passphrase check is running")]
    Busy,
    #[error("key file {0} exists, but the node is not set up")]
    KeyFileWithoutSetup(PathBuf),
    #[error("key file {0} belongs to another node")]
    KeyFileOfOtherNode(PathBuf),
    #[error(transparent)]
    Key(KeyUnwrapError),
    #[error(transparent)]
    Repository(RepositoryError),
    #[error(transparent)]
    KeyFile(#[from] KeyFileError),
    #[error("background task failed: {0}")]
    Task(#[from] JoinError),
}

impl From<KeyUnwrapError> for NodeError {
    fn from(error: KeyUnwrapError) -> Self {
        match error {
            KeyUnwrapError::WrongPassphrase => NodeError::WrongPassphrase,
            other => NodeError::Key(other),
        }
    }
}

impl From<RepositoryError> for NodeError {
    fn from(error: RepositoryError) -> Self {
        match error {
            RepositoryError::AlreadyExists => NodeError::AlreadyExists,
            other => NodeError::Repository(other),
        }
    }
}

impl From<TryAcquireError> for NodeError {
    fn from(_: TryAcquireError) -> Self {
        NodeError::Busy
    }
}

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
mod tests {
    use super::*;
    use crate::test_support;

    const PASSPHRASE: &str = "correct horse battery staple";
    const NEW_PASSPHRASE: &str = "another long passphrase";

    fn secret(passphrase: &str) -> Zeroizing<String> {
        Zeroizing::new(passphrase.to_owned())
    }

    fn has_master_key(node_service: &NodeService) -> bool {
        node_service.master_key.read().unwrap().is_some()
    }

    async fn stored_passphrase_works(node_repository: &NodeRepository, passphrase: &str) -> bool {
        let node_record = node_repository.find_own_record().await.unwrap().unwrap();
        node_record.unwrap_master_key(passphrase).is_ok()
    }

    #[tokio::test]
    async fn set_up_creates_record_and_key_file() {
        let (node_service, node_repository, _dir) = test_support::node_service().await;

        node_service
            .set_up("alice".into(), secret(PASSPHRASE))
            .await
            .unwrap();

        let node_record = node_repository.find_own_record().await.unwrap().unwrap();
        assert_eq!(node_record.name, "alice");
        let (key_file_node_id, _) = key_file::read(&node_service.key_file_path)
            .unwrap()
            .unwrap();
        assert_eq!(key_file_node_id, node_record.id);
        assert!(has_master_key(&node_service));
    }

    #[tokio::test]
    async fn set_up_rejects_second_setup() {
        let (node_service, _node_repository, _dir) = test_support::node_service().await;
        node_service
            .set_up("alice".into(), secret(PASSPHRASE))
            .await
            .unwrap();

        let result = node_service
            .set_up("bob".into(), secret(NEW_PASSPHRASE))
            .await;
        assert!(matches!(result, Err(NodeError::AlreadyExists)));
    }

    #[tokio::test]
    async fn set_up_rejects_invalid_name() {
        let (node_service, node_repository, _dir) = test_support::node_service().await;

        let result = node_service
            .set_up("alice smith".into(), secret(PASSPHRASE))
            .await;

        assert!(matches!(result, Err(NodeError::Invalid(_))));
        assert!(node_repository.find_own_record().await.unwrap().is_none());
    }

    #[tokio::test]
    async fn log_in_stores_master_key() {
        let (node_service, _node_repository, _dir) =
            test_support::set_up_node_service(PASSPHRASE).await;

        node_service.log_in(secret(PASSPHRASE)).await.unwrap();

        assert!(has_master_key(&node_service));
        assert!(node_service.key_file_path.exists());
    }

    #[tokio::test]
    async fn log_in_rejects_wrong_passphrase() {
        let (node_service, _node_repository, _dir) =
            test_support::set_up_node_service(PASSPHRASE).await;

        let result = node_service
            .log_in(secret("wrong horse battery staple"))
            .await;

        assert!(matches!(result, Err(NodeError::WrongPassphrase)));
        assert!(!has_master_key(&node_service));
    }

    #[tokio::test]
    async fn log_in_needs_setup() {
        let (node_service, _node_repository, _dir) = test_support::node_service().await;
        let result = node_service.log_in(secret(PASSPHRASE)).await;
        assert!(matches!(result, Err(NodeError::NotSetUp)));
    }

    #[tokio::test]
    async fn log_in_is_busy_during_other_check() {
        let (node_service, _node_repository, _dir) =
            test_support::set_up_node_service(PASSPHRASE).await;
        let _held_argon2_permit = node_service.try_argon2_permit().unwrap();

        let result = node_service.log_in(secret(PASSPHRASE)).await;
        assert!(matches!(result, Err(NodeError::Busy)));
    }

    #[tokio::test]
    async fn change_passphrase_rewraps_master_key() {
        let (node_service, node_repository, _dir) =
            test_support::set_up_node_service(PASSPHRASE).await;

        node_service
            .change_passphrase(secret(PASSPHRASE), secret(NEW_PASSPHRASE))
            .await
            .unwrap();

        assert!(stored_passphrase_works(&node_repository, NEW_PASSPHRASE).await);
        assert!(!stored_passphrase_works(&node_repository, PASSPHRASE).await);
    }

    #[tokio::test]
    async fn change_passphrase_rejects_wrong_old_passphrase() {
        let (node_service, node_repository, _dir) =
            test_support::set_up_node_service(PASSPHRASE).await;

        let result = node_service
            .change_passphrase(secret("wrong horse battery staple"), secret(NEW_PASSPHRASE))
            .await;

        assert!(matches!(result, Err(NodeError::WrongPassphrase)));
        assert!(stored_passphrase_works(&node_repository, PASSPHRASE).await);
    }

    #[tokio::test]
    async fn change_passphrase_rejects_short_new_passphrase() {
        let (node_service, node_repository, _dir) =
            test_support::set_up_node_service(PASSPHRASE).await;

        let result = node_service
            .change_passphrase(secret(PASSPHRASE), secret("too short"))
            .await;

        assert!(matches!(result, Err(NodeError::Invalid(_))));
        assert!(stored_passphrase_works(&node_repository, PASSPHRASE).await);
    }

    #[tokio::test]
    async fn loads_key_file_of_own_node() {
        let (node_service, node_repository, _dir) = test_support::node_service().await;
        let (node_record, master_key) = NodeRecord::new("alice".into(), PASSPHRASE);
        node_repository
            .insert_own_record(&node_record)
            .await
            .unwrap();
        key_file::write(&node_service.key_file_path, node_record.id, &master_key).unwrap();

        node_service.load_key_file().await.unwrap();
        assert!(has_master_key(&node_service));
    }

    #[tokio::test]
    async fn starts_locked_without_key_file() {
        let (node_service, _node_repository, _dir) = test_support::node_service().await;
        node_service.load_key_file().await.unwrap();
        assert!(!has_master_key(&node_service));
    }

    #[tokio::test]
    async fn rejects_key_file_of_other_node() {
        let (node_service, node_repository, _dir) = test_support::node_service().await;
        let (node_record, _) = NodeRecord::new("alice".into(), PASSPHRASE);
        node_repository
            .insert_own_record(&node_record)
            .await
            .unwrap();
        let other_node_id = Uuid::new_v4();
        key_file::write(
            &node_service.key_file_path,
            other_node_id,
            &MasterKey::generate(),
        )
        .unwrap();

        let result = node_service.load_key_file().await;
        assert!(matches!(result, Err(NodeError::KeyFileOfOtherNode(_))));
    }

    #[tokio::test]
    async fn rejects_key_file_without_setup() {
        let (node_service, _node_repository, _dir) = test_support::node_service().await;
        key_file::write(
            &node_service.key_file_path,
            Uuid::new_v4(),
            &MasterKey::generate(),
        )
        .unwrap();

        let result = node_service.load_key_file().await;
        assert!(matches!(result, Err(NodeError::KeyFileWithoutSetup(_))));
    }
}
