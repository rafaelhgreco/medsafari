//! Atualização dos dados do perfil; o nome fica travado depois do CRM verificado.

use std::sync::Arc;

use domain::modules::profile::{
    AcademicYear, Bio, FullName, InstitutionText, LattesUrl, Profile, Situation, UniversityRef,
};
use uuid::Uuid;

use crate::modules::auth::Principal;
use crate::modules::profile::{ProfileAppError, ProfileRepository, UniversityRepository};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateProfileInput {
    pub full_name: Option<String>,
    pub situation: Option<String>,
    pub preparing_residency: bool,
    pub university_id: Option<Uuid>,
    pub foreign_university: Option<String>,
    pub admission_year: Option<i32>,
    pub graduation_year: Option<i32>,
    pub bio: Option<String>,
    pub lattes_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileSummary {
    pub profile: Profile,
    pub complete: bool,
    pub full_name_locked: bool,
}

pub struct UpdateProfile {
    profiles: Arc<dyn ProfileRepository>,
    universities: Arc<dyn UniversityRepository>,
}

impl UpdateProfile {
    pub fn new(
        profiles: Arc<dyn ProfileRepository>,
        universities: Arc<dyn UniversityRepository>,
    ) -> Self {
        Self {
            profiles,
            universities,
        }
    }

    pub async fn execute(
        &self,
        principal: &Principal,
        input: UpdateProfileInput,
    ) -> Result<ProfileSummary, ProfileAppError> {
        principal.require_active()?;
        let profile = self.parse(input).await?;
        let stored = self.profiles.find(principal.user_id).await?;
        let full_name_locked = stored.as_ref().is_some_and(|s| s.full_name_locked);
        if full_name_locked
            && stored.as_ref().and_then(|s| s.profile.full_name.as_ref())
                != profile.full_name.as_ref()
        {
            return Err(ProfileAppError::NameLocked);
        }
        self.profiles.save(principal.user_id, &profile).await?;
        Ok(ProfileSummary {
            complete: profile.is_complete(),
            profile,
            full_name_locked,
        })
    }

    async fn parse(&self, input: UpdateProfileInput) -> Result<Profile, ProfileAppError> {
        let non_blank = |text: Option<String>| text.filter(|value| !value.trim().is_empty());
        let year = |value: Option<i32>| value.map(AcademicYear::parse).transpose();
        // Valida o que não precisa de banco antes de consultar a lista de universidades.
        let full_name = non_blank(input.full_name)
            .as_deref()
            .map(FullName::parse)
            .transpose()?;
        let situation = non_blank(input.situation)
            .as_deref()
            .map(Situation::parse)
            .transpose()?;
        let admission_year = year(input.admission_year)?;
        let graduation_year = year(input.graduation_year)?;
        let bio = Bio::parse_optional(input.bio.as_deref())?;
        let lattes = LattesUrl::parse_optional(input.lattes_url.as_deref())?;
        let university = self
            .university(input.university_id, non_blank(input.foreign_university))
            .await?;
        Ok(Profile {
            full_name,
            situation,
            preparing_residency: input.preparing_residency,
            university,
            admission_year,
            graduation_year,
            bio,
            lattes,
        })
    }

    async fn university(
        &self,
        listed: Option<Uuid>,
        foreign: Option<String>,
    ) -> Result<Option<UniversityRef>, ProfileAppError> {
        match (listed, foreign) {
            (Some(_), Some(_)) => Err(ProfileAppError::ConflictingUniversity),
            (Some(id), None) => {
                if self.universities.exists(id).await? {
                    Ok(Some(UniversityRef::Listed(id)))
                } else {
                    Err(ProfileAppError::UnknownReference)
                }
            }
            (None, Some(name)) => Ok(Some(UniversityRef::Foreign(InstitutionText::parse(&name)?))),
            (None, None) => Ok(None),
        }
    }
}

#[cfg(test)]
#[path = "__tests__/update_profile.usecase.test.rs"]
mod tests;
