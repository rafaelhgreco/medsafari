use crate::modules::profile::ProfileError;

const MAX_LEN: usize = 10;

/// Número de inscrição no CRM: só dígitos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrmNumber(String);

impl CrmNumber {
    pub fn parse(raw: &str) -> Result<Self, ProfileError> {
        let trimmed = raw.trim();
        let valid = !trimmed.is_empty()
            && trimmed.len() <= MAX_LEN
            && trimmed.chars().all(|c| c.is_ascii_digit());
        if !valid {
            return Err(ProfileError::InvalidCrmNumber);
        }
        Ok(Self(trimmed.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
#[path = "__tests__/crm_number.value_object.test.rs"]
mod tests;
