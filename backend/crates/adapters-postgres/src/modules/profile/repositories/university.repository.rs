use application::modules::profile::{University, UniversityRepository};
use application::shared::PortError;
use async_trait::async_trait;
use sqlx::Row;
use uuid::Uuid;

use crate::PgStore;
use crate::error::infra;

#[async_trait]
impl UniversityRepository for PgStore {
    /// A busca usa `position`, e não `LIKE`, para que `%` e `_` digitados valham como texto.
    async fn search(
        &self,
        query: Option<String>,
        limit: u32,
    ) -> Result<Vec<University>, PortError> {
        let rows = sqlx::query(
            "SELECT id, name, uf FROM universities
             WHERE $1::text IS NULL OR position(lower($1) in lower(name)) > 0
             ORDER BY name LIMIT $2",
        )
        .bind(query)
        .bind(i64::from(limit))
        .fetch_all(self.pool())
        .await
        .map_err(infra)?;
        rows.iter()
            .map(|row| {
                Ok(University {
                    id: row.try_get::<Uuid, _>("id").map_err(infra)?,
                    name: row.try_get("name").map_err(infra)?,
                    uf: row.try_get("uf").map_err(infra)?,
                })
            })
            .collect()
    }

    async fn exists(&self, id: Uuid) -> Result<bool, PortError> {
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM universities WHERE id = $1)")
            .bind(id)
            .fetch_one(self.pool())
            .await
            .map_err(infra)
    }
}
