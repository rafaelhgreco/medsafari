use crate::DomainError;

/// Versão de um documento legal (Termos de Uso ou Política de Privacidade).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentVersion(String);

impl DocumentVersion {
    pub fn new(value: impl Into<String>) -> Result<Self, DomainError> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(DomainError::InvalidDocumentVersion);
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
#[path = "__tests__/document_version.value_object.test.rs"]
mod tests;
