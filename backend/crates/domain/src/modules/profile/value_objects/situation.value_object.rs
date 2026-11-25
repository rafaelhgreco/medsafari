use crate::modules::profile::ProfileError;

/// Situação atual do usuário na carreira.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Situation {
    Estudante,
    Medico,
    Residente,
    Especialista,
}

impl Situation {
    pub fn parse(raw: &str) -> Result<Self, ProfileError> {
        match raw {
            "estudante" => Ok(Self::Estudante),
            "medico" => Ok(Self::Medico),
            "residente" => Ok(Self::Residente),
            "especialista" => Ok(Self::Especialista),
            other => Err(ProfileError::UnknownSituation(other.to_string())),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Estudante => "estudante",
            Self::Medico => "medico",
            Self::Residente => "residente",
            Self::Especialista => "especialista",
        }
    }

    /// Médico, residente e especialista já se formaram em Medicina.
    pub fn is_physician(&self) -> bool {
        !matches!(self, Self::Estudante)
    }
}

#[cfg(test)]
#[path = "__tests__/situation.value_object.test.rs"]
mod tests;
