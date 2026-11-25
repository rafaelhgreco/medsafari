use application::modules::notifications::{
    NewNotification, NotificationPayload, NotificationRepository, StoredNotification,
};
use application::shared::PortError;
use async_trait::async_trait;
use domain::modules::auth::UserId;
use domain::modules::notifications::NotificationKind;
use sqlx::Row;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::PgStore;
use crate::error::infra;

#[async_trait]
impl NotificationRepository for PgStore {
    /// O `payload` vira `jsonb` no próprio banco, a partir de duas listas, sem montar JSON à mão.
    async fn insert(&self, notification: NewNotification) -> Result<(), PortError> {
        let (keys, values): (Vec<&str>, Vec<&str>) = notification.payload.fields().unzip();
        sqlx::query(
            "INSERT INTO notifications (user_id, kind, payload, created_at)
             VALUES ($1, $2, COALESCE(jsonb_object($3::text[], $4::text[]), '{}'::jsonb), $5)",
        )
        .bind(notification.user_id.0)
        .bind(notification.kind.as_str())
        .bind(keys)
        .bind(values)
        .bind(notification.created_at)
        .execute(self.pool())
        .await
        .map_err(infra)?;
        Ok(())
    }

    async fn list(
        &self,
        user_id: UserId,
        limit: u32,
    ) -> Result<Vec<StoredNotification>, PortError> {
        let rows = sqlx::query(
            "SELECT id, kind, created_at, read_at,
                    ARRAY(SELECT key FROM jsonb_each_text(payload) ORDER BY key) AS keys,
                    ARRAY(SELECT value FROM jsonb_each_text(payload) ORDER BY key) AS vals
             FROM notifications WHERE user_id = $1
             ORDER BY created_at DESC, id LIMIT $2",
        )
        .bind(user_id.0)
        .bind(i64::from(limit))
        .fetch_all(self.pool())
        .await
        .map_err(infra)?;
        rows.iter()
            .map(|row| {
                let kind: String = row.try_get("kind").map_err(infra)?;
                let keys: Vec<String> = row.try_get("keys").map_err(infra)?;
                let vals: Vec<String> = row.try_get("vals").map_err(infra)?;
                let payload = keys
                    .iter()
                    .zip(&vals)
                    .fold(NotificationPayload::default(), |payload, (key, value)| {
                        payload.with(key, value)
                    });
                Ok(StoredNotification {
                    id: row.try_get("id").map_err(infra)?,
                    kind: NotificationKind::parse(&kind).ok_or_else(|| {
                        PortError::Infra(format!("stored notification kind is invalid: {kind}"))
                    })?,
                    payload,
                    created_at: row.try_get("created_at").map_err(infra)?,
                    read_at: row.try_get("read_at").map_err(infra)?,
                })
            })
            .collect()
    }

    async fn mark_read(
        &self,
        user_id: UserId,
        id: Uuid,
        at: OffsetDateTime,
    ) -> Result<bool, PortError> {
        let result = sqlx::query(
            "UPDATE notifications SET read_at = COALESCE(read_at, $3) WHERE id = $1 AND user_id = $2",
        )
        .bind(id)
        .bind(user_id.0)
        .bind(at)
        .execute(self.pool())
        .await
        .map_err(infra)?;
        Ok(result.rows_affected() > 0)
    }
}
