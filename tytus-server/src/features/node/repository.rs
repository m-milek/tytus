use sqlx::{Row, SqliteExecutor, SqlitePool, sqlite::SqliteRow};
use thiserror::Error;
use uuid::Uuid;

use super::NodeRecord;
use crate::platform::crypto::WrappedKey;

#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("the node record already exists")]
    AlreadyExists,
    #[error("node {0} does not exist")]
    NotFound(Uuid),
    #[error("node record has an invalid {0}")]
    InvalidRecord(&'static str),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

#[derive(Clone)]
pub struct NodeRepository {
    pool: SqlitePool,
}

impl NodeRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn insert(&self, node_record: &NodeRecord) -> Result<(), RepositoryError> {
        insert_node_record(&self.pool, node_record).await
    }

    pub async fn insert_own_record(&self, node_record: &NodeRecord) -> Result<(), RepositoryError> {
        let mut transaction = self.pool.begin().await?;
        insert_node_record(&mut *transaction, node_record).await?;

        sqlx::query("INSERT INTO node (singleton, node_id) VALUES (1, ?)")
            .bind(node_record.id)
            .execute(&mut *transaction)
            .await
            .map_err(unique_violation_as_exists)?;

        transaction.commit().await?;
        Ok(())
    }

    pub async fn find_own_record(&self) -> Result<Option<NodeRecord>, RepositoryError> {
        let row = sqlx::query(
            "SELECT nodes.id, name, salt, nonce, wrapped_master_key
             FROM nodes JOIN node ON node.node_id = nodes.id",
        )
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(row) => Ok(Some(from_row(&row)?)),
            None => Ok(None),
        }
    }

    pub async fn update(&self, node_record: &NodeRecord) -> Result<(), RepositoryError> {
        let update_result = sqlx::query(
            "UPDATE nodes SET name = ?, salt = ?, nonce = ?, wrapped_master_key = ?
             WHERE id = ?",
        )
        .bind(&node_record.name)
        .bind(node_record.wrapped_key.salt.as_slice())
        .bind(node_record.wrapped_key.nonce.as_slice())
        .bind(&node_record.wrapped_key.ciphertext)
        .bind(node_record.id)
        .execute(&self.pool)
        .await
        .map_err(unique_violation_as_exists)?;

        if update_result.rows_affected() == 0 {
            return Err(RepositoryError::NotFound(node_record.id));
        }
        Ok(())
    }

    pub async fn find_by_name(&self, name: &str) -> Result<Option<NodeRecord>, RepositoryError> {
        let row = sqlx::query(
            "SELECT id, name, salt, nonce, wrapped_master_key FROM nodes WHERE name = ?",
        )
        .bind(name)
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(row) => Ok(Some(from_row(&row)?)),
            None => Ok(None),
        }
    }
}

async fn insert_node_record<'e>(
    executor: impl SqliteExecutor<'e>,
    node_record: &NodeRecord,
) -> Result<(), RepositoryError> {
    sqlx::query(
        "INSERT INTO nodes (id, name, salt, nonce, wrapped_master_key)
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(node_record.id)
    .bind(&node_record.name)
    .bind(node_record.wrapped_key.salt.as_slice())
    .bind(node_record.wrapped_key.nonce.as_slice())
    .bind(&node_record.wrapped_key.ciphertext)
    .execute(executor)
    .await
    .map_err(unique_violation_as_exists)?;
    Ok(())
}

fn from_row(row: &SqliteRow) -> Result<NodeRecord, RepositoryError> {
    let salt: Vec<u8> = row.try_get("salt")?;
    let nonce: Vec<u8> = row.try_get("nonce")?;

    let wrapped_key = WrappedKey {
        salt: salt
            .try_into()
            .map_err(|_| RepositoryError::InvalidRecord("salt"))?,
        nonce: nonce
            .try_into()
            .map_err(|_| RepositoryError::InvalidRecord("nonce"))?,
        ciphertext: row.try_get("wrapped_master_key")?,
    };

    Ok(NodeRecord {
        id: row.try_get("id")?,
        name: row.try_get("name")?,
        wrapped_key,
    })
}

fn unique_violation_as_exists(error: sqlx::Error) -> RepositoryError {
    let is_unique_violation = error
        .as_database_error()
        .is_some_and(|e| e.is_unique_violation());

    if is_unique_violation {
        RepositoryError::AlreadyExists
    } else {
        RepositoryError::Database(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support;

    async fn empty_repository() -> NodeRepository {
        NodeRepository::new(test_support::memory_pool().await)
    }

    #[tokio::test]
    async fn finds_inserted_record() {
        let node_repository = empty_repository().await;
        let (node_record, _) = NodeRecord::new("alice".into(), "correct horse");
        node_repository.insert(&node_record).await.unwrap();

        let found_node_record = node_repository
            .find_by_name("alice")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(found_node_record.id, node_record.id);
        assert!(found_node_record.unwrap_master_key("correct horse").is_ok());
    }

    #[tokio::test]
    async fn rejects_taken_name() {
        let node_repository = empty_repository().await;
        let (alice, _) = NodeRecord::new("alice".into(), "correct horse");
        let (duplicate_node_record, _) = NodeRecord::new("alice".into(), "battery staple");
        node_repository.insert(&alice).await.unwrap();

        let result = node_repository.insert(&duplicate_node_record).await;
        assert!(matches!(result, Err(RepositoryError::AlreadyExists)));
    }

    #[tokio::test]
    async fn rename_keeps_master_key() {
        let node_repository = empty_repository().await;
        let (mut node_record, _) = NodeRecord::new("alice".into(), "correct horse");
        node_repository.insert(&node_record).await.unwrap();

        node_record.name = "alicja".into();
        node_repository.update(&node_record).await.unwrap();

        assert!(
            node_repository
                .find_by_name("alice")
                .await
                .unwrap()
                .is_none()
        );
        let found_node_record = node_repository
            .find_by_name("alicja")
            .await
            .unwrap()
            .unwrap();
        assert!(found_node_record.unwrap_master_key("correct horse").is_ok());
    }

    #[tokio::test]
    async fn update_rejects_unknown_record() {
        let node_repository = empty_repository().await;
        let (node_record, _) = NodeRecord::new("alice".into(), "correct horse");

        let result = node_repository.update(&node_record).await;
        assert!(matches!(result, Err(RepositoryError::NotFound(_))));
    }

    #[tokio::test]
    async fn finds_own_record() {
        let node_repository = empty_repository().await;
        assert!(node_repository.find_own_record().await.unwrap().is_none());

        let (node_record, _) = NodeRecord::new("alice".into(), "correct horse");
        node_repository
            .insert_own_record(&node_record)
            .await
            .unwrap();

        let found_node_record = node_repository.find_own_record().await.unwrap().unwrap();
        assert_eq!(found_node_record.id, node_record.id);
    }

    #[tokio::test]
    async fn rejects_second_own_record() {
        let node_repository = empty_repository().await;
        let (alice, _) = NodeRecord::new("alice".into(), "correct horse");
        let (bob, _) = NodeRecord::new("bob".into(), "battery staple");
        node_repository.insert_own_record(&alice).await.unwrap();

        let result = node_repository.insert_own_record(&bob).await;
        assert!(matches!(result, Err(RepositoryError::AlreadyExists)));
        assert!(node_repository.find_by_name("bob").await.unwrap().is_none());
    }
}
