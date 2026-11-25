use application::modules::profile::CrmRegistrationRepository;
use application::shared::PortError;
use async_trait::async_trait;
use domain::modules::auth::UserId;
use domain::modules::profile::{BrazilianUf, CrmNumber, CrmRegistration};
use sqlx::Row;
use uuid::Uuid;

use crate::PgStore;
use crate::error::{infra, infra_or_conflict};

fn stored(message: impl std::fmt::Display) -> PortError {
    PortError::Infra(format!("stored CRM registration is invalid: {message}"))
}

#[async_trait]
impl CrmRegistrationRepository for PgStore {
    async fn list(&self, user_id: UserId) -> Result<Vec<CrmRegistration>, PortError> {
        let rows = sqlx::query(
            "SELECT id, number, uf FROM crm_registrations WHERE user_id = $1 ORDER BY created_at, id",
        )
        .bind(user_id.0)
        .fetch_all(self.pool())
        .await
        .map_err(infra)?;
        rows.iter()
            .map(|row| {
                let number: String = row.try_get("number").map_err(infra)?;
                let uf: String = row.try_get("uf").map_err(infra)?;
                Ok(CrmRegistration::new(
                    row.try_get::<Uuid, _>("id").map_err(infra)?,
                    CrmNumber::parse(&number).map_err(stored)?,
                    BrazilianUf::parse(&uf).map_err(stored)?,
                ))
            })
            .collect()
    }

    async fn insert(&self, user_id: UserId, entry: &CrmRegistration) -> Result<(), PortError> {
        sqlx::query(
            "INSERT INTO crm_registrations (id, user_id, number, uf) VALUES ($1, $2, $3, $4)",
        )
        .bind(entry.id)
        .bind(user_id.0)
        .bind(entry.number.as_str())
        .bind(entry.uf.as_str())
        .execute(self.pool())
        .await
        .map_err(|error| infra_or_conflict(error, "crm registration"))?;
        Ok(())
    }

    async fn delete(&self, user_id: UserId, id: Uuid) -> Result<bool, PortError> {
        let result = sqlx::query("DELETE FROM crm_registrations WHERE id = $1 AND user_id = $2")
            .bind(id)
            .bind(user_id.0)
            .execute(self.pool())
            .await
            .map_err(infra)?;
        Ok(result.rows_affected() > 0)
    }
}
