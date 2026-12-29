use std::sync::Arc;

use async_trait::async_trait;
use contract::Scope;
use gateway_store::{ContentHash, FileStore, StoreError};
use rusqlite::{Row, params};

use crate::SqliteStore;
use crate::open::{READ, WRITE};
use crate::record::{damaged, one, owner, run};

#[async_trait]
impl FileStore for SqliteStore {
    async fn put_file(
        &self,
        scope: &Scope,
        hash: &ContentHash,
        bytes: Arc<[u8]>,
    ) -> Result<(), StoreError> {
        let sql = "INSERT INTO files (tenant, learner, hash, bytes)
                   VALUES (?1, ?2, ?3, ?4) ON CONFLICT DO NOTHING";
        let (tenant, learner) = owner(scope);
        let values = params![tenant, learner, hash.as_bytes(), &*bytes];
        self.step(WRITE, |connection| run(connection, sql, values).map(drop))
    }

    async fn file(&self, scope: &Scope, hash: &ContentHash) -> Result<Arc<[u8]>, StoreError> {
        let sql = "SELECT bytes FROM files
                   WHERE tenant = ?1 AND learner = ?2 AND hash = ?3";
        let (tenant, learner) = owner(scope);
        let values = params![tenant, learner, hash.as_bytes()];
        self.step(READ, |connection| one(connection, sql, values, bytes_from))?
            .ok_or(StoreError::NotFound)
    }
}

fn bytes_from(row: &Row<'_>) -> Result<Arc<[u8]>, StoreError> {
    let value = row.get_ref("bytes").ok();
    let bytes = value.and_then(|value| value.as_blob().ok());
    bytes.map(Arc::from).ok_or_else(|| damaged("a file"))
}
