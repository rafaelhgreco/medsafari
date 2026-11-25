use crate::modules::verification::VerificationError;

/// O que está sendo comprovado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerificationItemType {
    Matricula,
    Crm,
    Especialista,
    Residencia,
    Pos,
}

impl VerificationItemType {
    pub fn parse(raw: &str) -> Result<Self, VerificationError> {
        match raw {
            "matricula" => Ok(Self::Matricula),
            "crm" => Ok(Self::Crm),
            "especialista" => Ok(Self::Especialista),
            "residencia" => Ok(Self::Residencia),
            "pos" => Ok(Self::Pos),
            other => Err(VerificationError::UnknownValue(other.to_string())),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Matricula => "matricula",
            Self::Crm => "crm",
            Self::Especialista => "especialista",
            Self::Residencia => "residencia",
            Self::Pos => "pos",
        }
    }
}

#[cfg(test)]
#[path = "__tests__/verification_item_type.value_object.test.rs"]
mod tests;
