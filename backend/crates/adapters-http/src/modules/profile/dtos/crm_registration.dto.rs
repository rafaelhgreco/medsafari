use domain::modules::profile::CrmRegistration;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Serialize, ToSchema)]
pub struct CrmRegistrationDto {
    pub id: Uuid,
    pub number: String,
    pub uf: String,
}

impl From<&CrmRegistration> for CrmRegistrationDto {
    fn from(registration: &CrmRegistration) -> Self {
        Self {
            id: registration.id,
            number: registration.number.as_str().to_string(),
            uf: registration.uf.as_str().to_string(),
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AddCrmRegistrationBody {
    pub number: String,
    pub uf: String,
}
