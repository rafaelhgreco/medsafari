use crate::modules::profile::ProfileError;

const MAX_LEN: usize = 500;

/// Breve histórico em texto simples, com até 500 caracteres.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bio(String);

impl Bio {
    /// Texto ausente ou em branco vira `None`.
    pub fn parse_optional(raw: Option<&str>) -> Result<Option<Self>, ProfileError> {
        let Some(trimmed) = raw.map(str::trim).filter(|text| !text.is_empty()) else {
            return Ok(None);
        };
        let has_control = trimmed.chars().any(|c| c.is_control() && c != '\n');
        if trimmed.chars().count() > MAX_LEN || has_control {
            return Err(ProfileError::InvalidBio);
        }
        Ok(Some(Self(trimmed.to_string())))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
#[path = "__tests__/bio.value_object.test.rs"]
mod tests;
