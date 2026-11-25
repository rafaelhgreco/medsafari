use crate::modules::auth::AccessError;
use crate::shared::PortError;

#[derive(Debug, thiserror::Error)]
pub enum NotificationAppError {
    #[error(transparent)]
    Access(#[from] AccessError),
    #[error("notification not found")]
    NotFound,
    #[error(transparent)]
    Infra(#[from] PortError),
}
