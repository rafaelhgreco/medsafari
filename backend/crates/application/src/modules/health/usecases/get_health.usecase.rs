use std::sync::Arc;

use domain::modules::health::AppVersion;

use crate::modules::health::ports::{VersionError, VersionProvider};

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
#[path = "__tests__/get_health.usecase.test.rs"]
mod tests;
