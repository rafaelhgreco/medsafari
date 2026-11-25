use application::modules::verification::SuspensionRepository;
use application::shared::PortError;
use async_trait::async_trait;
use domain::modules::auth::UserId;
use time::OffsetDateTime;

use crate::PgStore;
use crate::error::infra;

#[async_trait]
impl SuspensionRepository for PgStore {
    async fn suspend_and_revoke_sessions(
        &self,
        user_id: UserId,
        at: OffsetDateTime,
    ) -> Result<(), PortError> {
        let mut tx = self.pool().begin().await.map_err(infra)?;
        sqlx::query("UPDATE users SET status = 'suspensa', deletion_due_at = NULL WHERE id = $1")
            .bind(user_id.0)
            .execute(&mut *tx)
            .await
            .map_err(infra)?;
        sqlx::query(
            "UPDATE sessions SET revoked_at = $2 WHERE user_id = $1 AND revoked_at IS NULL",
        )
        .bind(user_id.0)
        .bind(at)
        .execute(&mut *tx)
        .await
        .map_err(infra)?;
        tx.commit().await.map_err(infra)?;
        Ok(())
    }
}
