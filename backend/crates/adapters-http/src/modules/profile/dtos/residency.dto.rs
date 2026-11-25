use application::modules::profile::AddResidencyInput;
use domain::modules::profile::Residency;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Serialize, ToSchema)]
pub struct ResidencyDto {
    pub id: Uuid,
    pub specialty_id: Uuid,
    pub institution: String,
    pub start_year: i32,
    pub end_year: Option<i32>,
    pub status: String,
}

impl From<&Residency> for ResidencyDto {
    fn from(residency: &Residency) -> Self {
        Self {
            id: residency.id,
            specialty_id: residency.specialty_id,
            institution: residency.institution.as_str().to_string(),
            start_year: residency.start_year.value(),
            end_year: residency.end_year.map(|year| year.value()),
            status: residency.status.as_str().to_string(),
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AddResidencyBody {
    pub specialty_id: Uuid,
    pub institution: String,
    pub start_year: i32,
    pub end_year: Option<i32>,
    pub status: String,
}

impl From<AddResidencyBody> for AddResidencyInput {
    fn from(body: AddResidencyBody) -> Self {
        Self {
            specialty_id: body.specialty_id,
            institution: body.institution,
            start_year: body.start_year,
            end_year: body.end_year,
            status: body.status,
        }
    }
}
