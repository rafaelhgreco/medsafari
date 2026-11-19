use axum::Json;
use utoipa::OpenApi;

use crate::auth::access::{
    __path_access_request, __path_signup, __path_verify, AcceptedResponse, AccessRequestBody,
    SignupBody, TermsDto, VerifyBody, VerifyResponse,
};
use crate::error::Problem;
use crate::health::{__path_health, HealthResponse};

#[derive(OpenApi)]
#[openapi(
    paths(health, access_request, verify, signup),
    components(schemas(
        HealthResponse,
        Problem,
        AccessRequestBody,
        AcceptedResponse,
        VerifyBody,
        VerifyResponse,
        TermsDto,
        SignupBody
    ))
)]
pub struct ApiDoc;

pub async fn openapi() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}
