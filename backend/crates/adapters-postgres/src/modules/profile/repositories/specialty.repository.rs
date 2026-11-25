use application::modules::profile::{Specialty, SpecialtyRepository};
use application::shared::PortError;
use async_trait::async_trait;
use sqlx::Row;
use uuid::Uuid;

use crate::PgStore;
use crate::error::infra;

#[async_trait]
impl SpecialtyRepository for PgStore {
    async fn list(&self) -> Result<Vec<Specialty>, PortError> {
        let rows = sqlx::query("SELECT id, name FROM medical_specialties ORDER BY name")
            .fetch_all(self.pool())
            .await
            .map_err(infra)?;
        rows.iter()
            .map(|row| {
                Ok(Specialty {
                    id: row.try_get::<Uuid, _>("id").map_err(infra)?,
                    name: row.try_get("name").map_err(infra)?,
                })
            })
            .collect()
    }

    async fn exists(&self, id: Uuid) -> Result<bool, PortError> {
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM medical_specialties WHERE id = $1)")
            .bind(id)
            .fetch_one(self.pool())
            .await
            .map_err(infra)
    }
}
