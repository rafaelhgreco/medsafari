//! Camada de domínio: entidades, objetos de valor e erros de domínio.
//! Não depende de outras camadas, de runtime assíncrono nem de frameworks.

/// Versão da aplicação; garante que nunca seja vazia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppVersion(String);

impl AppVersion {
    pub fn new(value: impl Into<String>) -> Result<Self, DomainError> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(DomainError::EmptyVersion);
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum DomainError {
    #[error("application version must not be empty")]
    EmptyVersion,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ac_04_br_03_app_version_accepts_non_empty_text() {
        let version = AppVersion::new("1.2.3").unwrap();

        assert_eq!(version.as_str(), "1.2.3");
    }

    #[test]
    fn ac_04_br_03_app_version_rejects_empty_text() {
        assert_eq!(AppVersion::new(""), Err(DomainError::EmptyVersion));
    }

    #[test]
    fn ac_04_br_03_app_version_rejects_blank_text() {
        assert_eq!(AppVersion::new("   "), Err(DomainError::EmptyVersion));
    }
}
