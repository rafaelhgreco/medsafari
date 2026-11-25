use crate::modules::auth::AuthError;

const LEN: usize = 6;

/// Código de acesso de 6 dígitos numéricos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessCode(String);

impl AccessCode {
    pub fn parse(raw: &str) -> Result<Self, AuthError> {
        if raw.len() != LEN || !raw.bytes().all(|b| b.is_ascii_digit()) {
            return Err(AuthError::InvalidAccessCode);
        }
        Ok(Self(raw.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
#[path = "__tests__/access_code.value_object.test.rs"]
mod tests;
