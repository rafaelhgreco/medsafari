use crate::modules::account::AccountStatus;

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum AccountError {
    #[error("account cannot go from {from:?} to {to:?}")]
    InvalidTransition {
        from: AccountStatus,
        to: AccountStatus,
    },
    #[error("unknown account status `{0}`")]
    UnknownStatus(String),
}
