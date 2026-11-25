use crate::modules::auth::AccessError;
use crate::shared::PortError;

#[derive(Debug, thiserror::Error)]
pub enum PrivacyAppError {
    #[error(transparent)]
    Access(#[from] AccessError),
    #[error("the current public display terms must be accepted first")]
    ConsentRequired,
    #[error("author not found")]
    NotFound,
    #[error(transparent)]
    Infra(#[from] PortError),
}
