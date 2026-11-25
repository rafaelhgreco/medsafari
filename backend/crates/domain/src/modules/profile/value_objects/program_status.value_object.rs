use crate::modules::profile::ProfileError;

/// Andamento de uma residência ou pós-graduação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgramStatus {
    EmCurso,
    Concluida,
}

impl ProgramStatus {
    pub fn parse(raw: &str) -> Result<Self, ProfileError> {
        match raw {
            "em_curso" => Ok(Self::EmCurso),
            "concluida" => Ok(Self::Concluida),
            other => Err(ProfileError::UnknownProgramStatus(other.to_string())),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::EmCurso => "em_curso",
            Self::Concluida => "concluida",
        }
    }
}

#[cfg(test)]
#[path = "__tests__/program_status.value_object.test.rs"]
mod tests;
