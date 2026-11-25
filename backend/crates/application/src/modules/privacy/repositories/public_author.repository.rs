use async_trait::async_trait;
use domain::modules::auth::UserId;
use domain::modules::badges::Badge;
use domain::modules::privacy::{AuthorAccountState, DisplayMode};
use domain::modules::profile::Situation;
use uuid::Uuid;

use crate::shared::PortError;

/// O que a exibição do autor precisa saber dele; nunca inclui o número do CRM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorRecord {
    pub user_id: UserId,
    pub public_id: Uuid,
    pub display_mode: DisplayMode,
    pub account: AuthorAccountState,
    pub full_name: Option<String>,
    pub situation: Option<Situation>,
    /// Nome da universidade (da lista ou em texto livre).
    pub university: Option<String>,
    /// Selos não revogados; a exibição descarta os vencidos.
    pub badges: Vec<Badge>,
}

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait PublicAuthorRepository: Send + Sync {
    async fn find_by_public_id(&self, public_id: Uuid) -> Result<Option<AuthorRecord>, PortError>;
    /// Conta excluída não é encontrada: quem chama trata como autor excluído.
    async fn find_by_user(&self, user_id: UserId) -> Result<Option<AuthorRecord>, PortError>;
    async fn set_display_mode(&self, user_id: UserId, mode: DisplayMode) -> Result<(), PortError>;
}
