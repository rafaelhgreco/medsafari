use application::modules::verification::ApproveInput;
use serde::Deserialize;
use utoipa::ToSchema;

/// O que a curadoria conferiu; cada tipo de pedido usa só uma parte.
#[derive(Debug, Deserialize, ToSchema)]
pub struct ApproveBody {
    /// CRM: nome que consta no registro do CFM.
    pub registry_name: Option<String>,
    /// CRM: situação vista na Busca por Médicos; sem ela nada é decidido.
    pub observed_status: Option<String>,
    /// CRM: especialidades com RQE vistas na consulta.
    #[serde(default)]
    pub rqe_specialties: Vec<String>,
    /// Título de especialista sem RQE: a especialidade do certificado.
    pub specialty_title: Option<String>,
    /// Pós-graduação: a área é da saúde.
    pub health_area: Option<bool>,
}

impl From<ApproveBody> for ApproveInput {
    fn from(body: ApproveBody) -> Self {
        Self {
            registry_name: body.registry_name,
            observed_status: body.observed_status,
            rqe_specialties: body.rqe_specialties,
            specialty_title: body.specialty_title,
            health_area: body.health_area,
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RejectBody {
    /// `ilegivel`, `documento_vencido`, `nome_diferente`, `documento_nao_aceito` ou `outro`.
    pub reason: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RevokeBody {
    pub reason: String,
    /// Situação do CRM vista na reconferência.
    pub observed_status: Option<String>,
}
