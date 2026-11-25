use crate::modules::account::AccountError;

/// Situação da conta. Só `Ativa` usa todas as funções da área logada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountStatus {
    Ativa,
    Desativada,
    ExclusaoAgendada,
    Suspensa,
}

impl AccountStatus {
    pub fn parse(raw: &str) -> Result<Self, AccountError> {
        match raw {
            "ativa" => Ok(Self::Ativa),
            "desativada" => Ok(Self::Desativada),
            "exclusao_agendada" => Ok(Self::ExclusaoAgendada),
            "suspensa" => Ok(Self::Suspensa),
            other => Err(AccountError::UnknownStatus(other.to_string())),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Ativa => "ativa",
            Self::Desativada => "desativada",
            Self::ExclusaoAgendada => "exclusao_agendada",
            Self::Suspensa => "suspensa",
        }
    }

    pub fn deactivate(self) -> Result<Self, AccountError> {
        match self {
            Self::Ativa => Ok(Self::Desativada),
            from => Err(self.invalid(from, Self::Desativada)),
        }
    }

    pub fn schedule_deletion(self) -> Result<Self, AccountError> {
        match self {
            Self::Ativa | Self::Desativada => Ok(Self::ExclusaoAgendada),
            from => Err(self.invalid(from, Self::ExclusaoAgendada)),
        }
    }

    /// A conta suspensa só sai da suspensão por decisão da curadoria, nunca por login.
    pub fn reactivate(self) -> Result<Self, AccountError> {
        match self {
            Self::Desativada | Self::ExclusaoAgendada => Ok(Self::Ativa),
            from => Err(self.invalid(from, Self::Ativa)),
        }
    }

    pub fn suspend(self) -> Result<Self, AccountError> {
        match self {
            Self::Suspensa => Err(self.invalid(self, Self::Suspensa)),
            _ => Ok(Self::Suspensa),
        }
    }

    fn invalid(&self, from: Self, to: Self) -> AccountError {
        AccountError::InvalidTransition { from, to }
    }
}

#[cfg(test)]
#[path = "__tests__/account_status.value_object.test.rs"]
mod tests;
