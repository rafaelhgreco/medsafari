use application::modules::badges::{BadgeRepository, ExpiringBadge, NewBadge};
use application::shared::PortError;
use async_trait::async_trait;
use domain::modules::auth::{AccountStatus, Email, UserId};
use domain::modules::badges::{Badge, BadgeType};
use sqlx::Row;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::PgStore;
use crate::error::infra;

fn stored(message: impl std::fmt::Display) -> PortError {
    PortError::Infra(format!("stored badge is invalid: {message}"))
}

#[async_trait]
impl BadgeRepository for PgStore {
    async fn insert(&self, badge: NewBadge) -> Result<(), PortError> {
        sqlx::query(
            "INSERT INTO badges (id, user_id, type, detail, verification_id, valid_until)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(badge.id)
        .bind(badge.user_id.0)
        .bind(badge.kind.as_str())
        .bind(badge.detail)
        .bind(badge.verification_id)
        .bind(badge.valid_until)
        .execute(self.pool())
        .await
        .map_err(infra)?;
        Ok(())
    }

    async fn list_active(
        &self,
        user_id: UserId,
        now: OffsetDateTime,
    ) -> Result<Vec<Badge>, PortError> {
        let rows = sqlx::query(
            "SELECT id, type, detail, verification_id, valid_until, revoked_at FROM badges
             WHERE user_id = $1 AND revoked_at IS NULL AND (valid_until IS NULL OR valid_until >= $2)
             ORDER BY created_at, id",
        )
        .bind(user_id.0)
        .bind(now)
        .fetch_all(self.pool())
        .await
        .map_err(infra)?;
        rows.iter()
            .map(|row| {
                let kind: String = row.try_get("type").map_err(infra)?;
                Ok(Badge {
                    id: row.try_get("id").map_err(infra)?,
                    kind: BadgeType::parse(&kind).ok_or_else(|| stored(&kind))?,
                    detail: row.try_get("detail").map_err(infra)?,
                    verification_id: row.try_get("verification_id").map_err(infra)?,
                    valid_until: row.try_get("valid_until").map_err(infra)?,
                    revoked_at: row.try_get("revoked_at").map_err(infra)?,
                })
            })
            .collect()
    }

    async fn revoke_for_verification(
        &self,
        verification_id: Uuid,
        at: OffsetDateTime,
    ) -> Result<u64, PortError> {
        let result = sqlx::query(
            "UPDATE badges SET revoked_at = $2 WHERE verification_id = $1 AND revoked_at IS NULL",
        )
        .bind(verification_id)
        .bind(at)
        .execute(self.pool())
        .await
        .map_err(infra)?;
        Ok(result.rows_affected())
    }

    async fn revoke_all(&self, user_id: UserId, at: OffsetDateTime) -> Result<u64, PortError> {
        let result = sqlx::query(
            "UPDATE badges SET revoked_at = $2 WHERE user_id = $1 AND revoked_at IS NULL",
        )
        .bind(user_id.0)
        .bind(at)
        .execute(self.pool())
        .await
        .map_err(infra)?;
        Ok(result.rows_affected())
    }

    async fn revoke_expired(&self, now: OffsetDateTime) -> Result<u64, PortError> {
        let result = sqlx::query(
            "UPDATE badges SET revoked_at = $1
             WHERE revoked_at IS NULL AND valid_until IS NOT NULL AND valid_until < $1",
        )
        .bind(now)
        .execute(self.pool())
        .await
        .map_err(infra)?;
        Ok(result.rows_affected())
    }

    async fn expiring_students(
        &self,
        from: OffsetDateTime,
        to: OffsetDateTime,
    ) -> Result<Vec<ExpiringBadge>, PortError> {
        let rows = sqlx::query(
            "SELECT b.id, b.user_id, u.email, u.status, b.valid_until
             FROM badges b JOIN users u ON u.id = b.user_id
             WHERE b.type = 'estudante' AND b.revoked_at IS NULL AND b.warned_at IS NULL
               AND b.valid_until BETWEEN $1 AND $2
             ORDER BY b.valid_until, b.id",
        )
        .bind(from)
        .bind(to)
        .fetch_all(self.pool())
        .await
        .map_err(infra)?;
        rows.iter()
            .map(|row| {
                let email: String = row.try_get("email").map_err(infra)?;
                let status: String = row.try_get("status").map_err(infra)?;
                Ok(ExpiringBadge {
                    badge_id: row.try_get("id").map_err(infra)?,
                    user_id: UserId(row.try_get("user_id").map_err(infra)?),
                    email: Email::parse(&email).map_err(stored)?,
                    account: AccountStatus::parse(&status).map_err(stored)?,
                    valid_until: row.try_get("valid_until").map_err(infra)?,
                })
            })
            .collect()
    }

    async fn mark_warned(&self, badge_id: Uuid) -> Result<(), PortError> {
        sqlx::query("UPDATE badges SET warned_at = now() WHERE id = $1")
            .bind(badge_id)
            .execute(self.pool())
            .await
            .map_err(infra)?;
        Ok(())
    }
}
