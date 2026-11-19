//! Casos de uso e portas. Depende apenas do domínio.

mod ports;
mod progress;
mod request_access;
mod session;
mod settings;
mod signup;
mod verify_access;

pub use ports::*;
pub use progress::{ProgressError, RecordAttempt, RecordOutcome, SyncProgress};
pub use request_access::{RequestAccess, RequestAccessError};
pub use session::{IssuedSession, Principal, SessionError, SessionService, SessionView};
pub use settings::AuthSettings;
pub use signup::{AcceptTerms, AcceptedTerms, CompleteSignup, SignupError, TermsError};
pub use verify_access::{Credential, VerifyAccess, VerifyError, VerifyOutcome};

use std::sync::Arc;

use domain::{AppVersion, DomainError};

#[derive(Debug, thiserror::Error)]
pub enum VersionError {
    #[error("version unavailable: {0}")]
    Unavailable(String),
    #[error(transparent)]
    Invalid(#[from] DomainError),
}

/// Porta: de onde vem a versão da aplicação.
#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
pub trait VersionProvider: Send + Sync {
    fn version(&self) -> Result<AppVersion, VersionError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealthStatus {
    Ok,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Health {
    pub status: HealthStatus,
    pub version: AppVersion,
}

#[derive(Debug, thiserror::Error)]
pub enum GetHealthError {
    #[error(transparent)]
    Version(#[from] VersionError),
}

pub struct GetHealth {
    versions: Arc<dyn VersionProvider>,
}

impl GetHealth {
    pub fn new(versions: Arc<dyn VersionProvider>) -> Self {
        Self { versions }
    }

    pub fn execute(&self) -> Result<Health, GetHealthError> {
        let version = self.versions.version()?;
        Ok(Health {
            status: HealthStatus::Ok,
            version,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::AppVersion;
    use std::sync::Arc;

    fn use_case_with(provider: MockVersionProvider) -> GetHealth {
        GetHealth::new(Arc::new(provider))
    }

    #[test]
    fn ac_05_br_04_returns_version_from_replaced_port() {
        let mut provider = MockVersionProvider::new();
        provider
            .expect_version()
            .times(1)
            .returning(|| Ok(AppVersion::new("1.2.3").unwrap()));

        let health = use_case_with(provider).execute().unwrap();

        assert_eq!(health.version.as_str(), "1.2.3");
    }

    #[test]
    fn ac_01_br_01_reports_status_ok() {
        let mut provider = MockVersionProvider::new();
        provider
            .expect_version()
            .returning(|| Ok(AppVersion::new("0.1.0").unwrap()));

        let health = use_case_with(provider).execute().unwrap();

        assert_eq!(health.status, HealthStatus::Ok);
    }

    #[test]
    fn ac_03_br_05_propagates_version_failure() {
        let mut provider = MockVersionProvider::new();
        provider
            .expect_version()
            .returning(|| Err(VersionError::Unavailable("x".to_string())));

        let result = use_case_with(provider).execute();

        assert!(matches!(result, Err(GetHealthError::Version(_))));
    }
}
