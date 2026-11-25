use uuid::Uuid;

use crate::modules::profile::{AcademicYear, Bio, FullName, InstitutionText, LattesUrl, Situation};

/// Universidade escolhida da lista de cursos de Medicina ou informada em texto livre.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UniversityRef {
    Listed(Uuid),
    Foreign(InstitutionText),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Profile {
    pub full_name: Option<FullName>,
    pub situation: Option<Situation>,
    pub preparing_residency: bool,
    pub university: Option<UniversityRef>,
    pub admission_year: Option<AcademicYear>,
    pub graduation_year: Option<AcademicYear>,
    pub bio: Option<Bio>,
    pub lattes: Option<LattesUrl>,
}

impl Profile {
    /// Perfil completo: nome, situação e universidade; quem já é médico informa também o ano de conclusão.
    pub fn is_complete(&self) -> bool {
        let Some(situation) = self.situation else {
            return false;
        };
        let has_graduation = !situation.is_physician() || self.graduation_year.is_some();
        self.full_name.is_some() && self.university.is_some() && has_graduation
    }
}

#[cfg(test)]
#[path = "__tests__/profile.entity.test.rs"]
mod tests;
