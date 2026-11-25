use uuid::Uuid;

use crate::modules::profile::{AcademicYear, InstitutionText, ProfileError, ProgramStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PostgraduateKind {
    Mestrado,
    Doutorado,
}

impl PostgraduateKind {
    pub fn parse(raw: &str) -> Result<Self, ProfileError> {
        match raw {
            "mestrado" => Ok(Self::Mestrado),
            "doutorado" => Ok(Self::Doutorado),
            other => Err(ProfileError::UnknownPostgraduateKind(other.to_string())),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Mestrado => "mestrado",
            Self::Doutorado => "doutorado",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Postgraduate {
    pub id: Uuid,
    pub kind: PostgraduateKind,
    pub area: InstitutionText,
    pub institution: InstitutionText,
    pub year: Option<AcademicYear>,
    pub status: ProgramStatus,
}

impl Postgraduate {
    /// Só a pós-graduação concluída pode gerar selo.
    pub fn qualifies_for_badge(&self) -> bool {
        self.status == ProgramStatus::Concluida
    }
}

#[cfg(test)]
#[path = "__tests__/postgraduate.entity.test.rs"]
mod tests;
