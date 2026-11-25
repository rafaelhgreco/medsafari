use async_trait::async_trait;
use domain::modules::auth::UserId;
use domain::modules::profile::CrmRegistration;
use uuid::Uuid;

use crate::shared::PortError;

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait CrmRegistrationRepository: Send + Sync {
    async fn list(&self, user_id: UserId) -> Result<Vec<CrmRegistration>, PortError>;
    /// Entrada repetida devolve `PortError::Conflict`.
    async fn insert(&self, user_id: UserId, entry: &CrmRegistration) -> Result<(), PortError>;
    /// Devolve `false` quando a entrada não existe ou é de outro usuário.
    async fn delete(&self, user_id: UserId, id: Uuid) -> Result<bool, PortError>;
}
