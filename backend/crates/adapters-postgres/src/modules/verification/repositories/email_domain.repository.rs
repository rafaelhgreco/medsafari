use application::modules::verification::{DomainRequest, EmailDomainRepository};
use application::shared::PortError;
use async_trait::async_trait;
use domain::modules::auth::UserId;
use sqlx::Row;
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

    async fn recent_requests(&self, limit: u32) -> Result<Vec<DomainRequest>, PortError> {
        let rows = sqlx::query(
            "SELECT domain, count(*) AS requests, max(requested_at) AS last_requested_at
             FROM email_domain_requests GROUP BY domain
             ORDER BY count(*) DESC, max(requested_at) DESC, domain LIMIT $1",
        )
        .bind(i64::from(limit))
        .fetch_all(self.pool())
        .await
        .map_err(infra)?;
        rows.iter()
            .map(|row| {
                let requests: i64 = row.try_get("requests").map_err(infra)?;
                Ok(DomainRequest {
                    domain: row.try_get("domain").map_err(infra)?,
                    requests: u64::try_from(requests).unwrap_or(0),
                    last_requested_at: row.try_get("last_requested_at").map_err(infra)?,
                })
            })
            .collect()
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
