use async_trait::async_trait;
use domain::modules::auth::{DocumentVersion, UserId};
use time::OffsetDateTime;

use crate::shared::PortError;

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait DisplayConsentRepository: Send + Sync {
    async fn record(
        &self,
        user_id: UserId,
        version: DocumentVersion,
        ip: String,
        at: OffsetDateTime,
    ) -> Result<(), PortError>;
}
