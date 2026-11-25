use crate::modules::profile::ProfileError;

const MAX_LEN: usize = 120;

/// Nome completo, aparado, de 1 a 120 caracteres.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FullName(String);

impl FullName {
    pub fn parse(raw: &str) -> Result<Self, ProfileError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.chars().count() > MAX_LEN {
            return Err(ProfileError::InvalidFullName);
        }
        Ok(Self(trimmed.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
#[path = "__tests__/full_name.value_object.test.rs"]
mod tests;
