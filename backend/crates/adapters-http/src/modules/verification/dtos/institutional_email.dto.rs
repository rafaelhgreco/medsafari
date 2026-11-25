use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
pub struct RequestInstitutionalCodeBody {
    pub email: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ConfirmInstitutionalCodeBody {
    pub email: String,
    pub code: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct InstitutionalConfirmedResponse {
    pub status: &'static str,
}
