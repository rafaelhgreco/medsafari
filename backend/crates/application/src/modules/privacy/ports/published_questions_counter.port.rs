use async_trait::async_trait;
use domain::modules::auth::UserId;

use crate::shared::PortError;

/// Quantas questões o autor publicou; vem do módulo de questões.
#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait PublishedQuestionsCounter: Send + Sync {
    async fn count(&self, user_id: UserId) -> Result<u64, PortError>;
}
