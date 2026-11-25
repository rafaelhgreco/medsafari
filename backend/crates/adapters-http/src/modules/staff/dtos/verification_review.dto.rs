use application::modules::verification::ReviewView;
use domain::modules::verification::Verification;
use serde::Serialize;
use time::format_description::well_known::Rfc3339;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::profile::{CrmRegistrationDto, ProfileFieldsDto};

#[derive(Debug, Serialize, ToSchema)]
pub struct ReviewVerificationDto {
    pub id: Uuid,
    /// Dono do pedido; a equipe usa para registrar fraude.
    pub user_id: Uuid,
    pub item_type: String,
    pub item_id: Uuid,
    pub method: String,
    pub status: String,
    pub reason: Option<String>,
    pub rejection: Option<String>,
    pub submitted_at: String,
    pub decided_at: Option<String>,
    pub crm_conflict: bool,
    pub observed_status: Option<String>,
    pub observed_specialties: Vec<String>,
}

impl From<&Verification> for ReviewVerificationDto {
    fn from(verification: &Verification) -> Self {
        Self {
            id: verification.id,
            user_id: verification.user_id,
            item_type: verification.item_type.as_str().to_string(),
            item_id: verification.item_id,
            method: verification.method.as_str().to_string(),
            status: verification.status.as_str().to_string(),
            reason: verification.reason.clone(),
            rejection: verification.rejection.map(|r| r.as_str().to_string()),
            submitted_at: verification
                .submitted_at
                .format(&Rfc3339)
                .unwrap_or_default(),
            decided_at: verification
                .decided_at
                .and_then(|at| at.format(&Rfc3339).ok()),
            crm_conflict: verification.crm_conflict,
            observed_status: verification
                .observed_status
                .as_ref()
                .map(|status| status.as_text().to_string()),
            observed_specialties: verification.observed_specialties.clone(),
        }
    }
}

/// Pedido, dados do perfil e CRM lado a lado, para a revisão.
#[derive(Debug, Serialize, ToSchema)]
pub struct ReviewResponse {
    pub verification: ReviewVerificationDto,
    pub profile: Option<ProfileFieldsDto>,
    pub crm_registration: Option<CrmRegistrationDto>,
    pub issued_at: Option<String>,
    pub has_file: bool,
}

impl From<ReviewView> for ReviewResponse {
    fn from(view: ReviewView) -> Self {
        Self {
            verification: ReviewVerificationDto::from(&view.verification),
            profile: view.profile.as_ref().map(ProfileFieldsDto::from),
            crm_registration: view.crm_registration.as_ref().map(CrmRegistrationDto::from),
            issued_at: view.issued_at.and_then(|at| at.format(&Rfc3339).ok()),
            has_file: view.has_file,
        }
    }
}
