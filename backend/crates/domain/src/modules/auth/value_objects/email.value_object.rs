use crate::modules::auth::AuthError;

const MAX_LEN: usize = 254;

/// E-mail normalizado (sem espaços nas pontas, em minúsculas) e com formato válido.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Email(String);

impl Email {
    pub fn parse(raw: &str) -> Result<Self, AuthError> {
        let value = raw.trim().to_lowercase();
        if value.chars().count() > MAX_LEN || value.chars().any(char::is_whitespace) {
            return Err(AuthError::InvalidEmail);
        }
        let mut parts = value.split('@');
        let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
            return Err(AuthError::InvalidEmail);
        };
        let domain_ok = domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.');
        if local.is_empty() || !domain_ok {
            return Err(AuthError::InvalidEmail);
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Parte depois do `@`, já em minúsculas.
    pub fn domain(&self) -> &str {
        self.0.rsplit('@').next().unwrap_or_default()
    }
}

#[cfg(test)]
#[path = "__tests__/email.value_object.test.rs"]
mod tests;
