use application::modules::privacy::DisplayConsentRepository;
use application::shared::PortError;
use async_trait::async_trait;
use domain::modules::auth::{DocumentVersion, UserId};
use time::OffsetDateTime;

use crate::PgStore;
use crate::error::infra;

#[async_trait]
impl DisplayConsentRepository for PgStore {
    async fn record(
        &self,
        user_id: UserId,
        version: DocumentVersion,
        ip: String,
        at: OffsetDateTime,
    ) -> Result<(), PortError> {
        sqlx::query(
            "INSERT INTO terms_acceptances (user_id, document, version, accepted_at, ip)
             VALUES ($1, 'exibicao_publica', $2, $3, $4)",
        )
        .bind(user_id.0)
        .bind(version.as_str())
        .bind(at)
        .bind(ip)
        .execute(self.pool())
        .await
        .map_err(infra)?;
        Ok(())
    }
}
