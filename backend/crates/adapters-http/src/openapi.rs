use axum::Json;
use utoipa::{
    Modify, OpenApi,
    openapi::security::{ApiKey, ApiKeyValue, SecurityScheme},
};

use crate::error::Problem;
use crate::modules::auth::{
    __path_accept_terms, __path_access_request, __path_logout, __path_logout_all,
    __path_session_info, __path_signup, __path_verify, AcceptTermsBody, AcceptedResponse,
    AccessRequestBody, SessionResponse, SignupBody, TermsDto, VerifyBody, VerifyResponse,
};
use crate::modules::badges::{__path_list_badges, BadgeDto, BadgesResponse};
use crate::modules::health::{__path_health, HealthResponse};
use crate::modules::profile::{
    __path_add_crm_registration, __path_add_postgraduate, __path_add_residency, __path_get_profile,
    __path_list_specialties, __path_list_universities, __path_remove_crm_registration,
    __path_remove_postgraduate, __path_remove_residency, __path_update_profile,
    AddCrmRegistrationBody, AddPostgraduateBody, AddResidencyBody, CrmRegistrationDto,
    PostgraduateDto, ProfileFieldsDto, ProfileResponse, ProfileSummaryResponse, ResidencyDto,
    SpecialtyDto, UniversityDto, UpdateProfileBody,
};
use crate::modules::progress::{
    __path_record_attempt, __path_sync_progress, AttemptDto, SyncBody, SyncResponse,
};
use crate::modules::verification::{
    __path_confirm_institutional_code, __path_list_verifications,
    __path_request_institutional_code, __path_submit_verification, ConfirmInstitutionalCodeBody,
    InstitutionalConfirmedResponse, RequestInstitutionalCodeBody, SubmitVerificationForm,
    SubmittedVerificationResponse, VerificationItemDto,
};

/// Declara o cookie `session` como esquema de segurança das rotas protegidas.
struct SessionCookie;

impl Modify for SessionCookie {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "session",
            SecurityScheme::ApiKey(ApiKey::Cookie(ApiKeyValue::new("session"))),
        );
    }
}

#[derive(OpenApi)]
#[openapi(
    modifiers(&SessionCookie),
    paths(
        health,
        access_request,
        verify,
        signup,
        session_info,
        accept_terms,
        logout,
        logout_all,
        sync_progress,
        record_attempt,
        get_profile,
        update_profile,
        add_crm_registration,
        remove_crm_registration,
        add_residency,
        remove_residency,
        add_postgraduate,
        remove_postgraduate,
        list_universities,
        list_specialties,
        list_badges,
        list_verifications,
        submit_verification,
        request_institutional_code,
        confirm_institutional_code
    ),
    components(schemas(
        HealthResponse,
        Problem,
        AccessRequestBody,
        AcceptedResponse,
        VerifyBody,
        VerifyResponse,
        TermsDto,
        SignupBody,
        SessionResponse,
        AcceptTermsBody,
        AttemptDto,
        SyncBody,
        SyncResponse,
        ProfileFieldsDto,
        ProfileResponse,
        ProfileSummaryResponse,
        UpdateProfileBody,
        CrmRegistrationDto,
        AddCrmRegistrationBody,
        ResidencyDto,
        AddResidencyBody,
        PostgraduateDto,
        AddPostgraduateBody,
        UniversityDto,
        SpecialtyDto,
        BadgeDto,
        BadgesResponse,
        VerificationItemDto,
        SubmittedVerificationResponse,
        SubmitVerificationForm,
        RequestInstitutionalCodeBody,
        ConfirmInstitutionalCodeBody,
        InstitutionalConfirmedResponse
    ))
)]
pub struct ApiDoc;

pub async fn openapi() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}

#[cfg(test)]
#[path = "__tests__/openapi.test.rs"]
mod tests;
