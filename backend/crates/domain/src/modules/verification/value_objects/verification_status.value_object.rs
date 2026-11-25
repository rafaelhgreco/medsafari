use crate::modules::verification::VerificationError;

/// Andamento de um item verificável.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VerificationStatus {
    #[default]
    NaoEnviado,
    Pendente,
    Aprovado,
    Recusado,
    Revogado,
}

impl VerificationStatus {
    pub fn parse(raw: &str) -> Result<Self, VerificationError> {
        match raw {
            "nao_enviado" => Ok(Self::NaoEnviado),
            "pendente" => Ok(Self::Pendente),
            "aprovado" => Ok(Self::Aprovado),
            "recusado" => Ok(Self::Recusado),
            "revogado" => Ok(Self::Revogado),
            other => Err(VerificationError::UnknownValue(other.to_string())),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NaoEnviado => "nao_enviado",
            Self::Pendente => "pendente",
            Self::Aprovado => "aprovado",
            Self::Recusado => "recusado",
            Self::Revogado => "revogado",
        }
    }
}

#[cfg(test)]
#[path = "__tests__/verification_status.value_object.test.rs"]
mod tests;
