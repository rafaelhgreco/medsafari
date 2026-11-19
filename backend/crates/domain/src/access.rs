use crate::DomainError;

const LEN: usize = 6;

/// Código de acesso de 6 dígitos numéricos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessCode(String);

impl AccessCode {
    pub fn parse(raw: &str) -> Result<Self, DomainError> {
        if raw.len() != LEN || !raw.bytes().all(|b| b.is_ascii_digit()) {
            return Err(DomainError::InvalidAccessCode);
        }
        Ok(Self(raw.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ac_01_br_06_access_code_requires_six_digits() {
        assert_eq!(AccessCode::parse("483920").unwrap().as_str(), "483920");
        assert_eq!(AccessCode::parse("012345").unwrap().as_str(), "012345");
        assert_eq!(
            AccessCode::parse("48392"),
            Err(DomainError::InvalidAccessCode)
        );
        assert_eq!(
            AccessCode::parse("4839201"),
            Err(DomainError::InvalidAccessCode)
        );
        assert_eq!(
            AccessCode::parse("48392a"),
            Err(DomainError::InvalidAccessCode)
        );
        assert_eq!(
            AccessCode::parse("483 920"),
            Err(DomainError::InvalidAccessCode)
        );
    }
}
