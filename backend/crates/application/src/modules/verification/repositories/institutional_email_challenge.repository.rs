use async_trait::async_trait;
use domain::modules::auth::UserId;
use domain::modules::verification::InstitutionalEmailChallenge;

use crate::shared::PortError;

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait InstitutionalEmailChallengeRepository: Send + Sync {
    /// Grava o desafio novo e invalida os anteriores do mesmo usuário e e-mail.
    async fn replace(&self, challenge: &InstitutionalEmailChallenge) -> Result<(), PortError>;
    async fn find_open(
        &self,
        user_id: UserId,
        email: String,
    ) -> Result<Option<InstitutionalEmailChallenge>, PortError>;
    async fn save(&self, challenge: &InstitutionalEmailChallenge) -> Result<(), PortError>;
}
