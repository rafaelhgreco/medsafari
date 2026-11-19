use crate::DomainError;

const MAX_DISPLAY_NAME: usize = 80;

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

/// Nome de exibição opcional, aparado e com até 80 caracteres.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayName(String);

impl DisplayName {
    /// Texto ausente ou em branco vira `None`.
    pub fn parse_optional(raw: Option<&str>) -> Result<Option<Self>, DomainError> {
        let Some(trimmed) = raw.map(str::trim).filter(|text| !text.is_empty()) else {
            return Ok(None);
        };
        if trimmed.chars().count() > MAX_DISPLAY_NAME {
            return Err(DomainError::InvalidDisplayName);
        }
        Ok(Some(Self(trimmed.to_string())))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ac_17_br_13_document_version_rejects_blank() {
        assert_eq!(
            DocumentVersion::new(""),
            Err(DomainError::InvalidDocumentVersion)
        );
        assert_eq!(
            DocumentVersion::new("   "),
            Err(DomainError::InvalidDocumentVersion)
        );
        assert_eq!(DocumentVersion::new("2026-11").unwrap().as_str(), "2026-11");
    }

    #[test]
    fn ac_19_br_15_display_name_is_optional_and_trimmed() {
        assert_eq!(DisplayName::parse_optional(None), Ok(None));
        assert_eq!(DisplayName::parse_optional(Some("   ")), Ok(None));
        let name = DisplayName::parse_optional(Some("  Ana  "))
            .unwrap()
            .unwrap();

        assert_eq!(name.as_str(), "Ana");
    }

    #[test]
    fn ac_19_br_15_display_name_rejects_81_chars() {
        let ok = "a".repeat(80);
        let too_long = "a".repeat(81);

        assert!(DisplayName::parse_optional(Some(&ok)).unwrap().is_some());
        assert_eq!(
            DisplayName::parse_optional(Some(&too_long)),
            Err(DomainError::InvalidDisplayName)
        );
    }
}
