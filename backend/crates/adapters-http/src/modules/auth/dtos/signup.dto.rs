use serde::Deserialize;
use utoipa::ToSchema;

use crate::modules::auth::dtos::TermsDto;

#[derive(Debug, Deserialize, ToSchema)]
pub struct SignupBody {
    pub signup_token: String,
    pub accepted: TermsDto,
    pub display_name: Option<String>,
}
