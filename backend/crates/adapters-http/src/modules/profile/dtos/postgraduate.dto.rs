use application::modules::profile::AddPostgraduateInput;
use domain::modules::profile::Postgraduate;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Serialize, ToSchema)]
pub struct PostgraduateDto {
    pub id: Uuid,
    pub kind: String,
    pub area: String,
    pub institution: String,
    pub year: Option<i32>,
    pub status: String,
}

impl From<&Postgraduate> for PostgraduateDto {
    fn from(postgraduate: &Postgraduate) -> Self {
        Self {
            id: postgraduate.id,
            kind: postgraduate.kind.as_str().to_string(),
            area: postgraduate.area.as_str().to_string(),
            institution: postgraduate.institution.as_str().to_string(),
            year: postgraduate.year.map(|year| year.value()),
            status: postgraduate.status.as_str().to_string(),
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AddPostgraduateBody {
    pub kind: String,
    pub area: String,
    pub institution: String,
    pub year: Option<i32>,
    pub status: String,
}

impl From<AddPostgraduateBody> for AddPostgraduateInput {
    fn from(body: AddPostgraduateBody) -> Self {
        Self {
            kind: body.kind,
            area: body.area,
            institution: body.institution,
            year: body.year,
            status: body.status,
        }
    }
}
