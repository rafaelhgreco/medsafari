use serde::Deserialize;
use utoipa::ToSchema;

use crate::modules::auth::dtos::TermsDto;

#[derive(Debug, Deserialize, ToSchema)]
pub struct AcceptTermsBody {
    pub accepted: TermsDto,
}
