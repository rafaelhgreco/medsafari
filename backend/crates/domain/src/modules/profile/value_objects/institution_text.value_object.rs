use crate::modules::profile::ProfileError;

const MAX_LEN: usize = 200;

/// Texto livre curto (instituição ou área), aparado, de 1 a 200 caracteres.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstitutionText(String);

impl InstitutionText {
    pub fn parse(raw: &str) -> Result<Self, ProfileError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.chars().count() > MAX_LEN {
            return Err(ProfileError::InvalidInstitutionText);
        }
        Ok(Self(trimmed.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
#[path = "__tests__/institution_text.value_object.test.rs"]
mod tests;
