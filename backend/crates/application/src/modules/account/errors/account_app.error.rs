use domain::modules::auth::AccountError;

use crate::modules::auth::AccessError;
use crate::modules::notifications::NotificationAppError;
use crate::shared::PortError;

#[derive(Debug, thiserror::Error)]
pub enum AccountAppError {
    #[error(transparent)]
    Access(#[from] AccessError),
    #[error(transparent)]
    Invalid(#[from] AccountError),
    #[error("the typed email does not match the account email")]
    EmailMismatch,
    #[error("a data export was already requested in the last 24 hours")]
    TooSoon,
    #[error("not found")]
    NotFound,
    #[error(transparent)]
    Notify(#[from] NotificationAppError),
    #[error(transparent)]
    Infra(#[from] PortError),
}
