use axum::Json;
use utoipa::{
    Modify, OpenApi,
    openapi::security::{ApiKey, ApiKeyValue, SecurityScheme},
};

use crate::auth::access::{
    __path_access_request, __path_signup, __path_verify, AcceptedResponse, AccessRequestBody,
    SignupBody, TermsDto, VerifyBody, VerifyResponse,
};
use crate::auth::session::{
    __path_accept_terms, __path_logout, __path_logout_all, __path_session_info, AcceptTermsBody,
    SessionResponse,
};
use crate::error::Problem;
use crate::health::{__path_health, HealthResponse};
use crate::progress::{
    __path_record_attempt, __path_sync_progress, AttemptDto, SyncBody, SyncResponse,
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
        record_attempt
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
        SyncResponse
    ))
)]
pub struct ApiDoc;

pub async fn openapi() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}
