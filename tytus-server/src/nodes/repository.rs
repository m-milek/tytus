use sqlx::{Row, SqliteExecutor, SqlitePool, sqlite::SqliteRow};
use thiserror::Error;
use uuid::Uuid;

use super::NodeRecord;
use crate::keys::WrappedKey;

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

    pub async fn insert(&self, record: &NodeRecord) -> Result<(), RepositoryError> {
        insert_record(&self.pool, record).await
    }

    pub async fn insert_own(&self, record: &NodeRecord) -> Result<(), RepositoryError> {
        let mut transaction = self.pool.begin().await?;
        insert_record(&mut *transaction, record).await?;

        sqlx::query("INSERT INTO node (singleton, node_id) VALUES (1, ?)")
            .bind(record.id)
            .execute(&mut *transaction)
            .await
            .map_err(unique_violation_as_exists)?;

        transaction.commit().await?;
        Ok(())
    }

    pub async fn own(&self) -> Result<Option<NodeRecord>, RepositoryError> {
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

    pub async fn update(&self, record: &NodeRecord) -> Result<(), RepositoryError> {
        let result = sqlx::query(
            "UPDATE nodes SET name = ?, salt = ?, nonce = ?, wrapped_master_key = ?
             WHERE id = ?",
        )
        .bind(&record.name)
        .bind(record.wrapped_key.salt.as_slice())
        .bind(record.wrapped_key.nonce.as_slice())
        .bind(&record.wrapped_key.ciphertext)
        .bind(record.id)
        .execute(&self.pool)
        .await
        .map_err(unique_violation_as_exists)?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::NotFound(record.id));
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

async fn insert_record<'e>(
    executor: impl SqliteExecutor<'e>,
    record: &NodeRecord,
) -> Result<(), RepositoryError> {
    sqlx::query(
        "INSERT INTO nodes (id, name, salt, nonce, wrapped_master_key)
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(record.id)
    .bind(&record.name)
    .bind(record.wrapped_key.salt.as_slice())
    .bind(record.wrapped_key.nonce.as_slice())
    .bind(&record.wrapped_key.ciphertext)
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
    use crate::db;

    async fn repository() -> NodeRepository {
        NodeRepository::new(db::memory().await)
    }

    #[tokio::test]
    async fn finds_inserted_record() {
        let nodes = repository().await;
        let (record, _) = NodeRecord::new("alice".into(), "correct horse");
        nodes.insert(&record).await.unwrap();

        let found = nodes.find_by_name("alice").await.unwrap().unwrap();
        assert_eq!(found.id, record.id);
        assert!(found.unwrap_master_key("correct horse").is_ok());
    }

    #[tokio::test]
    async fn rejects_taken_name() {
        let nodes = repository().await;
        let (alice, _) = NodeRecord::new("alice".into(), "correct horse");
        let (other, _) = NodeRecord::new("alice".into(), "battery staple");
        nodes.insert(&alice).await.unwrap();

        let result = nodes.insert(&other).await;
        assert!(matches!(result, Err(RepositoryError::AlreadyExists)));
    }

    #[tokio::test]
    async fn rename_keeps_master_key() {
        let nodes = repository().await;
        let (mut record, _) = NodeRecord::new("alice".into(), "correct horse");
        nodes.insert(&record).await.unwrap();

        record.name = "alicja".into();
        nodes.update(&record).await.unwrap();

        assert!(nodes.find_by_name("alice").await.unwrap().is_none());
        let found = nodes.find_by_name("alicja").await.unwrap().unwrap();
        assert!(found.unwrap_master_key("correct horse").is_ok());
    }

    #[tokio::test]
    async fn update_rejects_unknown_record() {
        let nodes = repository().await;
        let (record, _) = NodeRecord::new("alice".into(), "correct horse");

        let result = nodes.update(&record).await;
        assert!(matches!(result, Err(RepositoryError::NotFound(_))));
    }

    #[tokio::test]
    async fn finds_own_record() {
        let nodes = repository().await;
        assert!(nodes.own().await.unwrap().is_none());

        let (record, _) = NodeRecord::new("alice".into(), "correct horse");
        nodes.insert_own(&record).await.unwrap();

        let found = nodes.own().await.unwrap().unwrap();
        assert_eq!(found.id, record.id);
    }

    #[tokio::test]
    async fn rejects_second_own_record() {
        let nodes = repository().await;
        let (alice, _) = NodeRecord::new("alice".into(), "correct horse");
        let (bob, _) = NodeRecord::new("bob".into(), "battery staple");
        nodes.insert_own(&alice).await.unwrap();

        let result = nodes.insert_own(&bob).await;
        assert!(matches!(result, Err(RepositoryError::AlreadyExists)));
        assert!(nodes.find_by_name("bob").await.unwrap().is_none());
    }
}
