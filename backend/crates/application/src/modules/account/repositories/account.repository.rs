use async_trait::async_trait;
use domain::modules::auth::{AccountStatus, Email, UserId};
use time::OffsetDateTime;

use crate::shared::PortError;

/// Conta cuja carência de exclusão acabou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueAccount {
    pub user_id: UserId,
    pub email: Email,
}

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
#[async_trait]
pub trait AccountRepository: Send + Sync {
    /// Muda o estado e o prazo de exclusão; com `revoke_sessions_at`, encerra todas as
    /// sessões na mesma transação.
    async fn set_status(
        &self,
        user_id: UserId,
        status: AccountStatus,
        deletion_due_at: Option<OffsetDateTime>,
        revoke_sessions_at: Option<OffsetDateTime>,
    ) -> Result<(), PortError>;
    /// Contas em exclusão agendada cujo prazo já passou.
    async fn due_for_deletion(
        &self,
        now: OffsetDateTime,
        limit: u32,
    ) -> Result<Vec<DueAccount>, PortError>;
    /// Chaves de todos os arquivos da conta (comprovantes e exportações).
    async fn stored_file_keys(&self, user_id: UserId) -> Result<Vec<String>, PortError>;
    /// Apaga os dados pessoais; os aceites de termos ficam sem ligação com a pessoa.
    async fn erase(&self, user_id: UserId) -> Result<(), PortError>;
}
