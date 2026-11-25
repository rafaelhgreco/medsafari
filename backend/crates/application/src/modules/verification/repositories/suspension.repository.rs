use async_trait::async_trait;
use domain::modules::auth::UserId;
use time::OffsetDateTime;

use crate::shared::PortError;

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait SuspensionRepository: Send + Sync {
    /// Suspende a conta e encerra todas as sessões, numa só transação.
    async fn suspend_and_revoke_sessions(
        &self,
        user_id: UserId,
        at: OffsetDateTime,
    ) -> Result<(), PortError>;
}
