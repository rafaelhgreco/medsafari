use domain::modules::auth::{AccountStatus, SessionId, UserId};

/// Quem está autenticado numa requisição.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Principal {
    pub user_id: UserId,
    pub session_id: SessionId,
    pub terms_pending: bool,
    pub account_status: AccountStatus,
    pub is_staff: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AccessError {
    #[error("the account is not active")]
    AccountNotActive,
    #[error("only staff can do this")]
    NotStaff,
}

impl Principal {
    /// Conta desativada só consulta a sessão, sai e reativa; o resto exige conta ativa.
    pub fn require_active(&self) -> Result<(), AccessError> {
        if self.account_status == AccountStatus::Ativa {
            Ok(())
        } else {
            Err(AccessError::AccountNotActive)
        }
    }

    pub fn require_staff(&self) -> Result<(), AccessError> {
        if self.is_staff {
            Ok(())
        } else {
            Err(AccessError::NotStaff)
        }
    }
}

#[cfg(test)]
#[path = "__tests__/principal.usecase.test.rs"]
mod tests;
