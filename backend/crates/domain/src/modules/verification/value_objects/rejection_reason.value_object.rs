use crate::modules::verification::VerificationError;

/// Motivo de recusa, sempre escolhido de uma lista.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RejectionReason {
    Ilegivel,
    DocumentoVencido,
    NomeDiferente,
    DocumentoNaoAceito,
    Outro,
}

impl RejectionReason {
    pub fn parse(raw: &str) -> Result<Self, VerificationError> {
        match raw {
            "ilegivel" => Ok(Self::Ilegivel),
            "documento_vencido" => Ok(Self::DocumentoVencido),
            "nome_diferente" => Ok(Self::NomeDiferente),
            "documento_nao_aceito" => Ok(Self::DocumentoNaoAceito),
            "outro" => Ok(Self::Outro),
            other => Err(VerificationError::UnknownValue(other.to_string())),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Ilegivel => "ilegivel",
            Self::DocumentoVencido => "documento_vencido",
            Self::NomeDiferente => "nome_diferente",
            Self::DocumentoNaoAceito => "documento_nao_aceito",
            Self::Outro => "outro",
        }
    }
}

#[cfg(test)]
#[path = "__tests__/rejection_reason.value_object.test.rs"]
mod tests;
