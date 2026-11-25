use crate::modules::auth::AuthError;

const MAX_DISPLAY_NAME: usize = 80;

/// Nome de exibição opcional, aparado e com até 80 caracteres.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayName(String);

impl DisplayName {
    /// Texto ausente ou em branco vira `None`.
    pub fn parse_optional(raw: Option<&str>) -> Result<Option<Self>, AuthError> {
        let Some(trimmed) = raw.map(str::trim).filter(|text| !text.is_empty()) else {
            return Ok(None);
        };
        if trimmed.chars().count() > MAX_DISPLAY_NAME {
            return Err(AuthError::InvalidDisplayName);
        }
        Ok(Some(Self(trimmed.to_string())))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
#[path = "__tests__/display_name.value_object.test.rs"]
mod tests;
