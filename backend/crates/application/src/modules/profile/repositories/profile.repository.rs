use async_trait::async_trait;
use domain::modules::auth::UserId;
use domain::modules::profile::Profile;

use crate::shared::PortError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredProfile {
    pub profile: Profile,
    pub full_name_locked: bool,
}

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait ProfileRepository: Send + Sync {
    async fn find(&self, user_id: UserId) -> Result<Option<StoredProfile>, PortError>;
    /// Grava os campos do perfil (cria a linha se for o primeiro uso); não mexe na trava do nome.
    async fn save(&self, user_id: UserId, profile: &Profile) -> Result<(), PortError>;
    /// Trava o nome completo; só uma nova verificação o destrava.
    async fn lock_full_name(&self, user_id: UserId) -> Result<(), PortError>;
}
