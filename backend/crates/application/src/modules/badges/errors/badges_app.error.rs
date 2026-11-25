use crate::modules::auth::AccessError;
use crate::shared::PortError;

#[derive(Debug, thiserror::Error)]
pub enum BadgesAppError {
    #[error(transparent)]
    Access(#[from] AccessError),
    #[error(transparent)]
    Infra(#[from] PortError),
}
