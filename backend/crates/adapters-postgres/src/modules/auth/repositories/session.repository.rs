use application::modules::auth::{NewSession, SessionRecord, SessionRepository};
use application::shared::PortError;
use async_trait::async_trait;
use domain::modules::auth::{AccountStatus, SessionId, UserId};
use sqlx::Row;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::PgStore;
use crate::error::infra;

#[async_trait]
impl SessionRepository for PgStore {
    async fn insert(&self, session: NewSession) -> Result<(), PortError> {
        sqlx::query(
            "INSERT INTO sessions
                (id, user_id, token_hash, user_agent_label, created_at, last_used_at, expires_at)
             VALUES ($1, $2, $3, $4, $5, $5, $6)",
        )
        .bind(session.id.0)
        .bind(session.user_id.0)
        .bind(&session.token_hash)
        .bind(&session.label)
        .bind(session.created_at)
        .bind(session.expires_at)
        .execute(self.pool())
        .await
        .map_err(infra)?;
        Ok(())
    }

    /// A expiração gravada já respeita o limite absoluto de 90 dias, porque
    /// `SessionPolicy::next_expiry` nunca passa de `criação + 90 dias`.
    async fn find_active(
        &self,
        token_hash: &str,
        now: OffsetDateTime,
    ) -> Result<Option<SessionRecord>, PortError> {
        let row = sqlx::query(
            "SELECT s.id, s.user_id, s.created_at, s.expires_at, u.status, u.is_staff
             FROM sessions s JOIN users u ON u.id = s.user_id
             WHERE s.token_hash = $1 AND s.revoked_at IS NULL AND s.expires_at > $2",
        )
        .bind(token_hash)
        .bind(now)
        .fetch_optional(self.pool())
        .await
        .map_err(infra)?;
        row.map(|row| {
            let status: String = row.try_get("status").map_err(infra)?;
            Ok(SessionRecord {
                id: SessionId(row.try_get::<Uuid, _>("id").map_err(infra)?),
                user_id: UserId(row.try_get::<Uuid, _>("user_id").map_err(infra)?),
                created_at: row.try_get("created_at").map_err(infra)?,
                expires_at: row.try_get("expires_at").map_err(infra)?,
                account_status: AccountStatus::parse(&status).map_err(|error| {
                    PortError::Infra(format!("stored status is invalid: {error}"))
                })?,
                is_staff: row.try_get("is_staff").map_err(infra)?,
            })
        })
        .transpose()
    }

    async fn touch(
        &self,
        id: SessionId,
        last_used_at: OffsetDateTime,
        new_expires_at: OffsetDateTime,
    ) -> Result<(), PortError> {
        sqlx::query("UPDATE sessions SET last_used_at = $2, expires_at = $3 WHERE id = $1")
            .bind(id.0)
            .bind(last_used_at)
            .bind(new_expires_at)
            .execute(self.pool())
            .await
            .map_err(infra)?;
        Ok(())
    }

    async fn revoke(&self, id: SessionId, now: OffsetDateTime) -> Result<(), PortError> {
        sqlx::query("UPDATE sessions SET revoked_at = $2 WHERE id = $1 AND revoked_at IS NULL")
            .bind(id.0)
            .bind(now)
            .execute(self.pool())
            .await
            .map_err(infra)?;
        Ok(())
    }

    async fn revoke_all(&self, user_id: UserId, now: OffsetDateTime) -> Result<(), PortError> {
        sqlx::query(
            "UPDATE sessions SET revoked_at = $2 WHERE user_id = $1 AND revoked_at IS NULL",
        )
        .bind(user_id.0)
        .bind(now)
        .execute(self.pool())
        .await
        .map_err(infra)?;
        Ok(())
    }
}
