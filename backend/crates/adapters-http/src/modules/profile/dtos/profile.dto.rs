use application::modules::profile::{ProfileSummary, ProfileView, UpdateProfileInput};
use domain::modules::profile::{Profile, UniversityRef};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::profile::dtos::{CrmRegistrationDto, PostgraduateDto, ResidencyDto};

/// Campos editáveis do perfil.
#[derive(Debug, Serialize, ToSchema)]
pub struct ProfileFieldsDto {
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

impl From<&Profile> for ProfileFieldsDto {
    fn from(profile: &Profile) -> Self {
        let (university_id, foreign_university) = match &profile.university {
            Some(UniversityRef::Listed(id)) => (Some(*id), None),
            Some(UniversityRef::Foreign(name)) => (None, Some(name.as_str().to_string())),
            None => (None, None),
        };
        Self {
            full_name: profile.full_name.as_ref().map(|v| v.as_str().to_string()),
            situation: profile.situation.map(|v| v.as_str().to_string()),
            preparing_residency: profile.preparing_residency,
            university_id,
            foreign_university,
            admission_year: profile.admission_year.map(|v| v.value()),
            graduation_year: profile.graduation_year.map(|v| v.value()),
            bio: profile.bio.as_ref().map(|v| v.as_str().to_string()),
            lattes_url: profile.lattes.as_ref().map(|v| v.as_str().to_string()),
        }
    }
}

/// Perfil completo com as entradas de CRM, residência e pós-graduação.
#[derive(Debug, Serialize, ToSchema)]
pub struct ProfileResponse {
    pub profile: ProfileFieldsDto,
    /// Perfil completo: exigido só para criar questões.
    pub complete: bool,
    pub full_name_locked: bool,
    pub crm_registrations: Vec<CrmRegistrationDto>,
    pub residencies: Vec<ResidencyDto>,
    pub postgraduates: Vec<PostgraduateDto>,
}

impl From<ProfileView> for ProfileResponse {
    fn from(view: ProfileView) -> Self {
        Self {
            profile: ProfileFieldsDto::from(&view.profile),
            complete: view.complete,
            full_name_locked: view.full_name_locked,
            crm_registrations: view.crm_registrations.iter().map(Into::into).collect(),
            residencies: view.residencies.iter().map(Into::into).collect(),
            postgraduates: view.postgraduates.iter().map(Into::into).collect(),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProfileSummaryResponse {
    pub profile: ProfileFieldsDto,
    pub complete: bool,
    pub full_name_locked: bool,
}

impl From<ProfileSummary> for ProfileSummaryResponse {
    fn from(summary: ProfileSummary) -> Self {
        Self {
            profile: ProfileFieldsDto::from(&summary.profile),
            complete: summary.complete,
            full_name_locked: summary.full_name_locked,
        }
    }
}

/// Substitui os campos do perfil; o que não vier é apagado.
#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateProfileBody {
    pub full_name: Option<String>,
    pub situation: Option<String>,
    #[serde(default)]
    pub preparing_residency: bool,
    pub university_id: Option<Uuid>,
    pub foreign_university: Option<String>,
    pub admission_year: Option<i32>,
    pub graduation_year: Option<i32>,
    pub bio: Option<String>,
    pub lattes_url: Option<String>,
}

impl From<UpdateProfileBody> for UpdateProfileInput {
    fn from(body: UpdateProfileBody) -> Self {
        Self {
            full_name: body.full_name,
            situation: body.situation,
            preparing_residency: body.preparing_residency,
            university_id: body.university_id,
            foreign_university: body.foreign_university,
            admission_year: body.admission_year,
            graduation_year: body.graduation_year,
            bio: body.bio,
            lattes_url: body.lattes_url,
        }
    }
}
