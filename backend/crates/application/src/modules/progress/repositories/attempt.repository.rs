use async_trait::async_trait;
use domain::modules::auth::UserId;
use domain::modules::progress::Attempt;
use time::OffsetDateTime;

use crate::shared::PortError;

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait AttemptRepository: Send + Sync {
    /// Devolve quantas tentativas eram novas.
    async fn insert_many(
        &self,
        user_id: UserId,
        attempts: &[Attempt],
        now: OffsetDateTime,
    ) -> Result<u32, PortError>;
    /// Devolve `true` quando a tentativa era nova.
    async fn insert_one(
        &self,
        user_id: UserId,
        attempt: &Attempt,
        now: OffsetDateTime,
    ) -> Result<bool, PortError>;
    async fn list(&self, user_id: UserId) -> Result<Vec<Attempt>, PortError>;
}
