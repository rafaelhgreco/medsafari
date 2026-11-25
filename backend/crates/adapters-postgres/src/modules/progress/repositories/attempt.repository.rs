use application::modules::progress::AttemptRepository;
use application::shared::PortError;
use async_trait::async_trait;
use domain::modules::auth::UserId;
use domain::modules::progress::{Attempt, AttemptId};
use sqlx::Row;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::PgStore;
use crate::error::infra;

const INSERT_MANY: &str = "
INSERT INTO attempts
    (attempt_id, user_id, question_id, selected_option, is_correct, answered_at, device_id, synced_at)
SELECT a.attempt_id, $2, a.question_id, a.selected_option, a.is_correct, a.answered_at, a.device_id, $8
FROM UNNEST($1::uuid[], $3::text[], $4::text[], $5::bool[], $6::timestamptz[], $7::uuid[])
    AS a(attempt_id, question_id, selected_option, is_correct, answered_at, device_id)
ON CONFLICT (attempt_id) DO NOTHING";

#[async_trait]
impl AttemptRepository for PgStore {
    async fn insert_many(
        &self,
        user_id: UserId,
        attempts: &[Attempt],
        now: OffsetDateTime,
    ) -> Result<u32, PortError> {
        if attempts.is_empty() {
            return Ok(0);
        }
        let ids: Vec<Uuid> = attempts.iter().map(|a| a.attempt_id.0).collect();
        let questions: Vec<&str> = attempts.iter().map(|a| a.question_id.as_str()).collect();
        let options: Vec<&str> = attempts
            .iter()
            .map(|a| a.selected_option.as_str())
            .collect();
        let correct: Vec<bool> = attempts.iter().map(|a| a.is_correct).collect();
        let answered: Vec<OffsetDateTime> = attempts.iter().map(|a| a.answered_at).collect();
        let devices: Vec<Option<Uuid>> = attempts.iter().map(|a| a.device_id).collect();

        let result = sqlx::query(INSERT_MANY)
            .bind(ids)
            .bind(user_id.0)
            .bind(questions)
            .bind(options)
            .bind(correct)
            .bind(answered)
            .bind(devices)
            .bind(now)
            .execute(self.pool())
            .await
            .map_err(infra)?;
        Ok(u32::try_from(result.rows_affected()).unwrap_or(u32::MAX))
    }

    async fn insert_one(
        &self,
        user_id: UserId,
        attempt: &Attempt,
        now: OffsetDateTime,
    ) -> Result<bool, PortError> {
        Ok(self
            .insert_many(user_id, std::slice::from_ref(attempt), now)
            .await?
            == 1)
    }

    async fn list(&self, user_id: UserId) -> Result<Vec<Attempt>, PortError> {
        let rows = sqlx::query(
            "SELECT attempt_id, question_id, selected_option, is_correct, answered_at, device_id
             FROM attempts WHERE user_id = $1 ORDER BY answered_at, attempt_id",
        )
        .bind(user_id.0)
        .fetch_all(self.pool())
        .await
        .map_err(infra)?;
        rows.iter()
            .map(|row| {
                Ok(Attempt {
                    attempt_id: AttemptId(row.try_get::<Uuid, _>("attempt_id").map_err(infra)?),
                    question_id: row.try_get("question_id").map_err(infra)?,
                    selected_option: row.try_get("selected_option").map_err(infra)?,
                    is_correct: row.try_get("is_correct").map_err(infra)?,
                    answered_at: row.try_get("answered_at").map_err(infra)?,
                    device_id: row.try_get("device_id").map_err(infra)?,
                })
            })
            .collect()
    }
}
