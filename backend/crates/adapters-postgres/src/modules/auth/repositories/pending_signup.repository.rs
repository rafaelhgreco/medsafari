use application::modules::auth::PendingSignupRepository;
use application::shared::PortError;
use async_trait::async_trait;
use domain::modules::auth::Email;
use time::OffsetDateTime;

use crate::PgStore;
use crate::error::infra;

#[async_trait]
impl PendingSignupRepository for PgStore {
    async fn insert(
        &self,
        email: &Email,
        token_hash: &str,
        expires_at: OffsetDateTime,
    ) -> Result<(), PortError> {
        sqlx::query(
            "INSERT INTO pending_signups (email, token_hash, expires_at) VALUES ($1, $2, $3)",
        )
        .bind(email.as_str())
        .bind(token_hash)
        .bind(expires_at)
        .execute(self.pool())
        .await
        .map_err(infra)?;
        Ok(())
    }

    async fn consume(
        &self,
        token_hash: &str,
        now: OffsetDateTime,
    ) -> Result<Option<Email>, PortError> {
        let email: Option<String> = sqlx::query_scalar(
            "UPDATE pending_signups SET used_at = $2
             WHERE token_hash = $1 AND used_at IS NULL AND expires_at > $2
             RETURNING email",
        )
        .bind(token_hash)
        .bind(now)
        .fetch_optional(self.pool())
        .await
        .map_err(infra)?;
        email
            .map(|raw| {
                Email::parse(&raw)
                    .map_err(|error| PortError::Infra(format!("stored email is invalid: {error}")))
            })
            .transpose()
    }
}
