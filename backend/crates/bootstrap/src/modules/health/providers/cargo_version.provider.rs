use application::modules::health::{VersionError, VersionProvider};
use domain::modules::health::AppVersion;

/// Adaptador da porta `VersionProvider`: lê a versão definida no Cargo.
pub struct CargoVersion;

impl VersionProvider for CargoVersion {
    fn version(&self) -> Result<AppVersion, VersionError> {
        Ok(AppVersion::new(env!("CARGO_PKG_VERSION"))?)
    }
}

#[cfg(test)]
#[path = "__tests__/cargo_version.provider.test.rs"]
mod tests;
