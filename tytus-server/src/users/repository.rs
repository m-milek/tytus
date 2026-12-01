use sqlx::{Row, SqliteExecutor, SqlitePool, sqlite::SqliteRow};
use thiserror::Error;
use uuid::Uuid;

use super::User;
use crate::keys::WrappedKey;

#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("username {0} is taken")]
    UsernameTaken(String),
    #[error("the node already has an owner")]
    OwnerExists,
    #[error("user {0} does not exist")]
    NotFound(Uuid),
    #[error("user record has an invalid {0}")]
    InvalidRecord(&'static str),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

#[derive(Clone)]
pub struct UserRepository {
    pool: SqlitePool,
}

impl UserRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn insert(&self, user: &User) -> Result<(), RepositoryError> {
        insert_user(&self.pool, user).await
    }

    pub async fn insert_owner(&self, user: &User) -> Result<(), RepositoryError> {
        let mut transaction = self.pool.begin().await?;
        insert_user(&mut *transaction, user).await?;

        sqlx::query("INSERT INTO node (singleton, owner_id) VALUES (1, ?)")
            .bind(user.id)
            .execute(&mut *transaction)
            .await
            .map_err(|e| unique_violation_as(e, RepositoryError::OwnerExists))?;

        transaction.commit().await?;
        Ok(())
    }

    pub async fn owner(&self) -> Result<Option<User>, RepositoryError> {
        let row = sqlx::query(
            "SELECT users.id, username, salt, nonce, wrapped_master_key
             FROM users JOIN node ON node.owner_id = users.id",
        )
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(row) => Ok(Some(from_row(&row)?)),
            None => Ok(None),
        }
    }

    pub async fn update(&self, user: &User) -> Result<(), RepositoryError> {
        let result = sqlx::query(
            "UPDATE users SET username = ?, salt = ?, nonce = ?, wrapped_master_key = ?
             WHERE id = ?",
        )
        .bind(&user.username)
        .bind(user.wrapped_key.salt.as_slice())
        .bind(user.wrapped_key.nonce.as_slice())
        .bind(&user.wrapped_key.ciphertext)
        .bind(user.id)
        .execute(&self.pool)
        .await
        .map_err(|e| {
            unique_violation_as(e, RepositoryError::UsernameTaken(user.username.clone()))
        })?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::NotFound(user.id));
        }
        Ok(())
    }

    pub async fn find_by_username(&self, username: &str) -> Result<Option<User>, RepositoryError> {
        let row = sqlx::query(
            "SELECT id, username, salt, nonce, wrapped_master_key FROM users WHERE username = ?",
        )
        .bind(username)
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(row) => Ok(Some(from_row(&row)?)),
            None => Ok(None),
        }
    }
}

async fn insert_user<'e>(
    executor: impl SqliteExecutor<'e>,
    user: &User,
) -> Result<(), RepositoryError> {
    sqlx::query(
        "INSERT INTO users (id, username, salt, nonce, wrapped_master_key)
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(user.id)
    .bind(&user.username)
    .bind(user.wrapped_key.salt.as_slice())
    .bind(user.wrapped_key.nonce.as_slice())
    .bind(&user.wrapped_key.ciphertext)
    .execute(executor)
    .await
    .map_err(|e| unique_violation_as(e, RepositoryError::UsernameTaken(user.username.clone())))?;
    Ok(())
}

fn from_row(row: &SqliteRow) -> Result<User, RepositoryError> {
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

    Ok(User {
        id: row.try_get("id")?,
        username: row.try_get("username")?,
        wrapped_key,
    })
}

fn unique_violation_as(error: sqlx::Error, violation: RepositoryError) -> RepositoryError {
    let is_unique_violation = error
        .as_database_error()
        .is_some_and(|e| e.is_unique_violation());

    if is_unique_violation {
        violation
    } else {
        RepositoryError::Database(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    async fn repository() -> UserRepository {
        UserRepository::new(db::memory().await)
    }

    #[tokio::test]
    async fn finds_inserted_user() {
        let users = repository().await;
        let (user, _) = User::new("alice".into(), "correct horse");
        users.insert(&user).await.unwrap();

        let found = users.find_by_username("alice").await.unwrap().unwrap();
        assert_eq!(found.id, user.id);
        assert!(found.unwrap_master_key("correct horse").is_ok());
    }

    #[tokio::test]
    async fn rejects_taken_username() {
        let users = repository().await;
        let (alice, _) = User::new("alice".into(), "correct horse");
        let (other, _) = User::new("alice".into(), "battery staple");
        users.insert(&alice).await.unwrap();

        let result = users.insert(&other).await;
        assert!(matches!(result, Err(RepositoryError::UsernameTaken(_))));
    }

    #[tokio::test]
    async fn rename_keeps_master_key() {
        let users = repository().await;
        let (mut user, _) = User::new("alice".into(), "correct horse");
        users.insert(&user).await.unwrap();

        user.username = "alicja".into();
        users.update(&user).await.unwrap();

        assert!(users.find_by_username("alice").await.unwrap().is_none());
        let found = users.find_by_username("alicja").await.unwrap().unwrap();
        assert!(found.unwrap_master_key("correct horse").is_ok());
    }

    #[tokio::test]
    async fn update_rejects_unknown_user() {
        let users = repository().await;
        let (user, _) = User::new("alice".into(), "correct horse");

        let result = users.update(&user).await;
        assert!(matches!(result, Err(RepositoryError::NotFound(_))));
    }

    #[tokio::test]
    async fn finds_owner() {
        let users = repository().await;
        assert!(users.owner().await.unwrap().is_none());

        let (owner, _) = User::new("alice".into(), "correct horse");
        users.insert_owner(&owner).await.unwrap();

        let found = users.owner().await.unwrap().unwrap();
        assert_eq!(found.id, owner.id);
    }

    #[tokio::test]
    async fn rejects_second_owner() {
        let users = repository().await;
        let (alice, _) = User::new("alice".into(), "correct horse");
        let (bob, _) = User::new("bob".into(), "battery staple");
        users.insert_owner(&alice).await.unwrap();

        let result = users.insert_owner(&bob).await;
        assert!(matches!(result, Err(RepositoryError::OwnerExists)));
        assert!(users.find_by_username("bob").await.unwrap().is_none());
    }
}
