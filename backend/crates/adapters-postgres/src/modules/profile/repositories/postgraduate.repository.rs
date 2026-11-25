use application::modules::profile::PostgraduateRepository;
use application::shared::PortError;
use async_trait::async_trait;
use domain::modules::auth::UserId;
use domain::modules::profile::{
    AcademicYear, InstitutionText, Postgraduate, PostgraduateKind, ProgramStatus,
};
use sqlx::Row;
use uuid::Uuid;

use crate::PgStore;
use crate::error::{infra, infra_or_conflict};

fn stored(message: impl std::fmt::Display) -> PortError {
    PortError::Infra(format!("stored postgraduate is invalid: {message}"))
}

#[async_trait]
impl PostgraduateRepository for PgStore {
    async fn list(&self, user_id: UserId) -> Result<Vec<Postgraduate>, PortError> {
        let rows = sqlx::query(
            "SELECT id, kind, area, institution, year, status
             FROM postgraduates WHERE user_id = $1 ORDER BY year, id",
        )
        .bind(user_id.0)
        .fetch_all(self.pool())
        .await
        .map_err(infra)?;
        rows.iter()
            .map(|row| {
                let kind: String = row.try_get("kind").map_err(infra)?;
                let area: String = row.try_get("area").map_err(infra)?;
                let institution: String = row.try_get("institution").map_err(infra)?;
                let status: String = row.try_get("status").map_err(infra)?;
                let year: Option<i32> = row.try_get("year").map_err(infra)?;
                Ok(Postgraduate {
                    id: row.try_get::<Uuid, _>("id").map_err(infra)?,
                    kind: PostgraduateKind::parse(&kind).map_err(stored)?,
                    area: InstitutionText::parse(&area).map_err(stored)?,
                    institution: InstitutionText::parse(&institution).map_err(stored)?,
                    year: year.map(AcademicYear::parse).transpose().map_err(stored)?,
                    status: ProgramStatus::parse(&status).map_err(stored)?,
                })
            })
            .collect()
    }

    async fn insert(&self, user_id: UserId, entry: &Postgraduate) -> Result<(), PortError> {
        sqlx::query(
            "INSERT INTO postgraduates (id, user_id, kind, area, institution, year, status)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(entry.id)
        .bind(user_id.0)
        .bind(entry.kind.as_str())
        .bind(entry.area.as_str())
        .bind(entry.institution.as_str())
        .bind(entry.year.map(|year| year.value()))
        .bind(entry.status.as_str())
        .execute(self.pool())
        .await
        .map_err(|error| infra_or_conflict(error, "postgraduate"))?;
        Ok(())
    }

    async fn delete(&self, user_id: UserId, id: Uuid) -> Result<bool, PortError> {
        let result = sqlx::query("DELETE FROM postgraduates WHERE id = $1 AND user_id = $2")
            .bind(id)
            .bind(user_id.0)
            .execute(self.pool())
            .await
            .map_err(infra)?;
        Ok(result.rows_affected() > 0)
    }
}
