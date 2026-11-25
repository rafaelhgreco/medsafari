use application::modules::verification::EmailDomainRepository;
use application::shared::PortError;
use async_trait::async_trait;
use domain::modules::auth::UserId;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::PgStore;
use crate::error::infra;

#[async_trait]
impl EmailDomainRepository for PgStore {
    async fn university_for_domain(&self, domain: String) -> Result<Option<Uuid>, PortError> {
        sqlx::query_scalar("SELECT university_id FROM university_email_domains WHERE domain = $1")
            .bind(domain)
            .fetch_optional(self.pool())
            .await
            .map_err(infra)
    }

    async fn record_request(
        &self,
        user_id: UserId,
        domain: String,
        at: OffsetDateTime,
    ) -> Result<(), PortError> {
        sqlx::query(
            "INSERT INTO email_domain_requests (user_id, domain, requested_at) VALUES ($1, $2, $3)",
        )
        .bind(user_id.0)
        .bind(domain)
        .bind(at)
        .execute(self.pool())
        .await
        .map_err(infra)?;
        Ok(())
    }
}
