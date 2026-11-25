use application::modules::profile::{Specialty, University};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

#[derive(Debug, Serialize, ToSchema)]
pub struct UniversityDto {
    pub id: Uuid,
    pub name: String,
    pub uf: String,
}

impl From<University> for UniversityDto {
    fn from(university: University) -> Self {
        Self {
            id: university.id,
            name: university.name,
            uf: university.uf,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SpecialtyDto {
    pub id: Uuid,
    pub name: String,
}

impl From<Specialty> for SpecialtyDto {
    fn from(specialty: Specialty) -> Self {
        Self {
            id: specialty.id,
            name: specialty.name,
        }
    }
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct UniversityQuery {
    /// Trecho do nome da universidade.
    pub q: Option<String>,
    /// Quantidade máxima de resultados (padrão 10, máximo 50).
    pub limit: Option<u32>,
}
