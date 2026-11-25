use application::modules::profile::ResidencyRepository;
use application::shared::PortError;
use async_trait::async_trait;
use domain::modules::auth::UserId;
use domain::modules::profile::{AcademicYear, InstitutionText, ProgramStatus, Residency};
use sqlx::Row;
use uuid::Uuid;

use crate::PgStore;
use crate::error::{infra, infra_or_conflict};

fn stored(message: impl std::fmt::Display) -> PortError {
    PortError::Infra(format!("stored residency is invalid: {message}"))
}

#[async_trait]
impl ResidencyRepository for PgStore {
    async fn list(&self, user_id: UserId) -> Result<Vec<Residency>, PortError> {
        let rows = sqlx::query(
            "SELECT id, specialty_id, institution, start_year, end_year, status
             FROM residencies WHERE user_id = $1 ORDER BY start_year, id",
        )
        .bind(user_id.0)
        .fetch_all(self.pool())
        .await
        .map_err(infra)?;
        rows.iter()
            .map(|row| {
                let institution: String = row.try_get("institution").map_err(infra)?;
                let status: String = row.try_get("status").map_err(infra)?;
                let end: Option<i32> = row.try_get("end_year").map_err(infra)?;
                Residency::new(
                    row.try_get::<Uuid, _>("id").map_err(infra)?,
                    row.try_get::<Uuid, _>("specialty_id").map_err(infra)?,
                    InstitutionText::parse(&institution).map_err(stored)?,
                    AcademicYear::parse(row.try_get("start_year").map_err(infra)?)
                        .map_err(stored)?,
                    end.map(AcademicYear::parse).transpose().map_err(stored)?,
                    ProgramStatus::parse(&status).map_err(stored)?,
                )
                .map_err(stored)
            })
            .collect()
    }

    async fn insert(&self, user_id: UserId, entry: &Residency) -> Result<(), PortError> {
        sqlx::query(
            "INSERT INTO residencies (id, user_id, specialty_id, institution, start_year, end_year, status)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(entry.id)
        .bind(user_id.0)
        .bind(entry.specialty_id)
        .bind(entry.institution.as_str())
        .bind(entry.start_year.value())
        .bind(entry.end_year.map(|year| year.value()))
        .bind(entry.status.as_str())
        .execute(self.pool())
        .await
        .map_err(|error| infra_or_conflict(error, "residency"))?;
        Ok(())
    }

    async fn delete(&self, user_id: UserId, id: Uuid) -> Result<bool, PortError> {
        let result = sqlx::query("DELETE FROM residencies WHERE id = $1 AND user_id = $2")
            .bind(id)
            .bind(user_id.0)
            .execute(self.pool())
            .await
            .map_err(infra)?;
        Ok(result.rows_affected() > 0)
    }
}
