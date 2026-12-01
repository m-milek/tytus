use std::sync::{Arc, RwLock};

use sqlx::SqlitePool;

use crate::{keys::MasterKey, nodes::NodeRepository};

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub nodes: NodeRepository,
    master_key: Arc<RwLock<Option<MasterKey>>>,
}

impl AppState {
    pub fn new(pool: SqlitePool) -> Self {
        Self {
            nodes: NodeRepository::new(pool.clone()),
            pool,
            master_key: Arc::default(),
        }
    }

    pub fn set_master_key(&self, master_key: MasterKey) {
        *self.master_key.write().expect("master key lock") = Some(master_key);
    }
}
