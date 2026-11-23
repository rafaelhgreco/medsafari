use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::modules::auth::dtos::TermsDto;

/// Credencial: `{token}` (link) ou `{email, code}` (código de 6 dígitos).
#[derive(Debug, Deserialize, ToSchema)]
pub struct VerifyBody {
    pub token: Option<String>,
    pub email: Option<String>,
    pub code: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum VerifyResponse {
    Authenticated,
    TermsRequired {
        signup_token: String,
        expires_at: String,
        terms: TermsDto,
    },
}
