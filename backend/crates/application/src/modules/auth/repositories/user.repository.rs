use async_trait::async_trait;
use domain::modules::auth::{AccountStatus, DocumentVersion, Email, UserId};
use time::OffsetDateTime;

use crate::modules::auth::TermsVersions;
use crate::shared::PortError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Document {
    Terms,
    Privacy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub id: UserId,
    pub email: Email,
    pub display_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewUser {
    pub id: UserId,
    pub email: Email,
    pub display_name: Option<String>,
    pub verified_at: OffsetDateTime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Acceptance {
    pub document: Document,
    pub version: DocumentVersion,
    pub accepted_at: OffsetDateTime,
    pub ip: String,
}

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, PortError>;
    async fn find_by_id(&self, id: UserId) -> Result<Option<User>, PortError>;
    /// Cria usuário e aceites numa transação; e-mail já existente devolve o usuário existente.
    async fn create_with_acceptances(
        &self,
        user: NewUser,
        acceptances: Vec<Acceptance>,
    ) -> Result<User, PortError>;
    async fn find_account_status(&self, id: UserId) -> Result<Option<AccountStatus>, PortError>;
    /// Cancela a exclusão agendada: a conta volta a `ativa` e o prazo é apagado.
    async fn cancel_scheduled_deletion(&self, id: UserId) -> Result<(), PortError>;
    async fn latest_accepted(&self, id: UserId) -> Result<Option<TermsVersions>, PortError>;
    async fn record_acceptances(
        &self,
        id: UserId,
        acceptances: Vec<Acceptance>,
    ) -> Result<(), PortError>;
}
