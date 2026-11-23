use crate::modules::health::errors::HealthError;

/// Versão da aplicação; garante que nunca seja vazia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppVersion(String);

impl AppVersion {
    pub fn new(value: impl Into<String>) -> Result<Self, HealthError> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(HealthError::EmptyVersion);
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
#[path = "__tests__/app_version.value_object.test.rs"]
mod tests;
