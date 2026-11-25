use crate::modules::verification::VerificationError;

/// Como o item é verificado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerificationMethod {
    CarteiraCrm,
    EmailInstitucional,
    Comprovante,
}

impl VerificationMethod {
    pub fn parse(raw: &str) -> Result<Self, VerificationError> {
        match raw {
            "carteira_crm" => Ok(Self::CarteiraCrm),
            "email_institucional" => Ok(Self::EmailInstitucional),
            "comprovante" => Ok(Self::Comprovante),
            other => Err(VerificationError::UnknownValue(other.to_string())),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::CarteiraCrm => "carteira_crm",
            Self::EmailInstitucional => "email_institucional",
            Self::Comprovante => "comprovante",
        }
    }
}

#[cfg(test)]
#[path = "__tests__/verification_method.value_object.test.rs"]
mod tests;
