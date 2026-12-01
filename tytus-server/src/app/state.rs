use std::sync::Arc;

use sqlx::SqlitePool;

use crate::{
    features::node::{NodeRepository, NodeService},
    platform::{config::Config, sessions::Sessions},
};

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub node_service: NodeService,
    pub sessions: Sessions,
    pub config: Arc<Config>,
}

impl AppState {
    pub fn new(pool: SqlitePool, config: Config) -> Self {
        let node_repository = NodeRepository::new(pool.clone());
        Self {
            node_service: NodeService::new(node_repository, config.key_file.clone()),
            pool,
            sessions: Sessions::default(),
            config: Arc::new(config),
        }
    }
}
