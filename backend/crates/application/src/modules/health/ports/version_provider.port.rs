use domain::modules::health::{AppVersion, HealthError};

#[derive(Debug, thiserror::Error)]
pub enum VersionError {
    #[error("version unavailable: {0}")]
    Unavailable(String),
    #[error(transparent)]
    Invalid(#[from] HealthError),
}

/// Porta: de onde vem a versão da aplicação.
#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
pub trait VersionProvider: Send + Sync {
    fn version(&self) -> Result<AppVersion, VersionError>;
}
