use domain::modules::profile::ProfileError;

use crate::modules::auth::AccessError;
use crate::shared::PortError;

#[derive(Debug, thiserror::Error)]
pub enum ProfileAppError {
    #[error(transparent)]
    Access(#[from] AccessError),
    #[error(transparent)]
    Invalid(#[from] ProfileError),
    #[error("the full name is locked after the CRM was verified")]
    NameLocked,
    #[error("the university or specialty does not exist")]
    UnknownReference,
    #[error("the university is either listed or free text, not both")]
    ConflictingUniversity,
    #[error("this entry already exists")]
    Duplicate,
    #[error("entry not found")]
    NotFound,
    #[error(transparent)]
    Infra(PortError),
}

impl From<PortError> for ProfileAppError {
    fn from(error: PortError) -> Self {
        match error {
            PortError::Conflict(_) => Self::Duplicate,
            other => Self::Infra(other),
        }
    }
}
