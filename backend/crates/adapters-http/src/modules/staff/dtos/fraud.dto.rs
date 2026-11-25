use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
pub struct FraudBody {
    /// O que foi confirmado; fica registrado e vai no aviso ao usuário.
    pub note: String,
}
