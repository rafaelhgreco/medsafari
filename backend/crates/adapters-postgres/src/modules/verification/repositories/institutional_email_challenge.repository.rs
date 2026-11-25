use application::modules::verification::InstitutionalEmailChallengeRepository;
use application::shared::PortError;
use async_trait::async_trait;
use domain::modules::auth::UserId;
use domain::modules::verification::InstitutionalEmailChallenge;
use sqlx::Row;

use crate::PgStore;
use crate::error::infra;

#[async_trait]
impl InstitutionalEmailChallengeRepository for PgStore {
    async fn replace(&self, challenge: &InstitutionalEmailChallenge) -> Result<(), PortError> {
        let mut tx = self.pool().begin().await.map_err(infra)?;
        sqlx::query(
            "UPDATE institutional_email_challenges SET invalidated_at = now()
             WHERE user_id = $1 AND email = $2 AND used_at IS NULL AND invalidated_at IS NULL",
        )
        .bind(challenge.user_id)
        .bind(&challenge.email)
        .execute(&mut *tx)
        .await
        .map_err(infra)?;
        sqlx::query(
            "INSERT INTO institutional_email_challenges
                (id, user_id, email, code_hash, attempts, expires_at)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(challenge.id)
        .bind(challenge.user_id)
        .bind(&challenge.email)
        .bind(&challenge.code_hash)
        .bind(i16::from(challenge.attempts))
        .bind(challenge.expires_at)
        .execute(&mut *tx)
        .await
        .map_err(infra)?;
        tx.commit().await.map_err(infra)?;
        Ok(())
    }

    async fn find_open(
        &self,
        user_id: UserId,
        email: String,
    ) -> Result<Option<InstitutionalEmailChallenge>, PortError> {
        let row = sqlx::query(
            "SELECT id, user_id, email, code_hash, attempts, expires_at, used_at
             FROM institutional_email_challenges
             WHERE user_id = $1 AND email = $2 AND used_at IS NULL AND invalidated_at IS NULL
             ORDER BY created_at DESC, id LIMIT 1",
        )
        .bind(user_id.0)
        .bind(email)
        .fetch_optional(self.pool())
        .await
        .map_err(infra)?;
        row.map(|row| {
            let attempts: i16 = row.try_get("attempts").map_err(infra)?;
            Ok(InstitutionalEmailChallenge {
                id: row.try_get("id").map_err(infra)?,
                user_id: row.try_get("user_id").map_err(infra)?,
                email: row.try_get("email").map_err(infra)?,
                code_hash: row.try_get("code_hash").map_err(infra)?,
                attempts: u8::try_from(attempts).unwrap_or(u8::MAX),
                expires_at: row.try_get("expires_at").map_err(infra)?,
                used_at: row.try_get("used_at").map_err(infra)?,
            })
        })
        .transpose()
    }

    /// As tentativas só sobem: duas requisições simultâneas não devolvem tentativas gastas.
    async fn save(&self, challenge: &InstitutionalEmailChallenge) -> Result<(), PortError> {
        sqlx::query(
            "UPDATE institutional_email_challenges
             SET attempts = GREATEST(attempts, $2), used_at = COALESCE(used_at, $3)
             WHERE id = $1",
        )
        .bind(challenge.id)
        .bind(i16::from(challenge.attempts))
        .bind(challenge.used_at)
        .execute(self.pool())
        .await
        .map_err(infra)?;
        Ok(())
    }
}
