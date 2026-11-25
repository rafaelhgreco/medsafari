use application::modules::account::{AccountRepository, DueAccount};
use application::shared::PortError;
use async_trait::async_trait;
use domain::modules::auth::{AccountStatus, Email, UserId};
use sqlx::Row;
use time::OffsetDateTime;

use crate::PgStore;
use crate::error::infra;

#[async_trait]
impl AccountRepository for PgStore {
    async fn set_status(
        &self,
        user_id: UserId,
        status: AccountStatus,
        deletion_due_at: Option<OffsetDateTime>,
        revoke_sessions_at: Option<OffsetDateTime>,
    ) -> Result<(), PortError> {
        let mut tx = self.pool().begin().await.map_err(infra)?;
        sqlx::query("UPDATE users SET status = $2, deletion_due_at = $3 WHERE id = $1")
            .bind(user_id.0)
            .bind(status.as_str())
            .bind(deletion_due_at)
            .execute(&mut *tx)
            .await
            .map_err(infra)?;
        if let Some(at) = revoke_sessions_at {
            sqlx::query(
                "UPDATE sessions SET revoked_at = $2 WHERE user_id = $1 AND revoked_at IS NULL",
            )
            .bind(user_id.0)
            .bind(at)
            .execute(&mut *tx)
            .await
            .map_err(infra)?;
        }
        tx.commit().await.map_err(infra)?;
        Ok(())
    }

    async fn due_for_deletion(
        &self,
        now: OffsetDateTime,
        limit: u32,
    ) -> Result<Vec<DueAccount>, PortError> {
        let rows = sqlx::query(
            "SELECT id, email FROM users
             WHERE status = 'exclusao_agendada' AND deletion_due_at <= $1
             ORDER BY deletion_due_at, id LIMIT $2",
        )
        .bind(now)
        .bind(i64::from(limit))
        .fetch_all(self.pool())
        .await
        .map_err(infra)?;
        rows.iter()
            .map(|row| {
                let email: String = row.try_get("email").map_err(infra)?;
                Ok(DueAccount {
                    user_id: UserId(row.try_get("id").map_err(infra)?),
                    email: Email::parse(&email).map_err(|error| {
                        PortError::Infra(format!("stored email is invalid: {error}"))
                    })?,
                })
            })
            .collect()
    }

    async fn stored_file_keys(&self, user_id: UserId) -> Result<Vec<String>, PortError> {
        sqlx::query_scalar(
            "SELECT file_key FROM verifications WHERE user_id = $1 AND file_key IS NOT NULL
             UNION ALL
             SELECT file_key FROM data_exports WHERE user_id = $1",
        )
        .bind(user_id.0)
        .fetch_all(self.pool())
        .await
        .map_err(infra)
    }

    /// Os aceites de termos ficam, sem a pessoa: `user_id` vira nulo pela chave estrangeira
    /// e o IP é apagado antes. O resto dos dados sai em cascata com o usuário.
    async fn erase(&self, user_id: UserId) -> Result<(), PortError> {
        let mut tx = self.pool().begin().await.map_err(infra)?;
        sqlx::query("UPDATE terms_acceptances SET ip = '' WHERE user_id = $1")
            .bind(user_id.0)
            .execute(&mut *tx)
            .await
            .map_err(infra)?;
        sqlx::query(
            "DELETE FROM login_requests WHERE email = (SELECT email FROM users WHERE id = $1)",
        )
        .bind(user_id.0)
        .execute(&mut *tx)
        .await
        .map_err(infra)?;
        sqlx::query(
            "DELETE FROM pending_signups WHERE email = (SELECT email FROM users WHERE id = $1)",
        )
        .bind(user_id.0)
        .execute(&mut *tx)
        .await
        .map_err(infra)?;
        sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(user_id.0)
            .execute(&mut *tx)
            .await
            .map_err(infra)?;
        tx.commit().await.map_err(infra)?;
        Ok(())
    }
}
