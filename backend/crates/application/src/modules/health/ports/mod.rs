#[path = "version_provider.port.rs"]
mod version_provider_port;

#[cfg(any(test, feature = "mocks"))]
pub use version_provider_port::MockVersionProvider;
pub use version_provider_port::{VersionError, VersionProvider};
