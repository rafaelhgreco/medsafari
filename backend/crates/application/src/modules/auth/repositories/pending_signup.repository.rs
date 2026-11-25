use async_trait::async_trait;
use domain::modules::auth::Email;
use time::OffsetDateTime;

use crate::shared::PortError;

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait PendingSignupRepository: Send + Sync {
    async fn insert(
        &self,
        email: &Email,
        token_hash: &str,
        expires_at: OffsetDateTime,
    ) -> Result<(), PortError>;
    async fn consume(
        &self,
        token_hash: &str,
        now: OffsetDateTime,
    ) -> Result<Option<Email>, PortError>;
}
