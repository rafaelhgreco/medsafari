mod ports;
mod usecases;

#[cfg(any(test, feature = "mocks"))]
pub use ports::MockVersionProvider;
pub use ports::{VersionError, VersionProvider};
pub use usecases::{GetHealth, GetHealthError, Health, HealthStatus};
