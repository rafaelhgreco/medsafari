use application::modules::badges::BadgesView;
use serde::Serialize;
use time::format_description::well_known::Rfc3339;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct BadgeDto {
    /// `estudante`, `medico`, `residente`, `especialista`, `mestre` ou `doutor`.
    pub kind: String,
    /// Ex.: a especialidade de "Especialista · Cardiologia".
    pub detail: Option<String>,
    pub valid_until: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct BadgesResponse {
    /// O selo que aparece no cartão da questão.
    pub primary: Option<String>,
    pub badges: Vec<BadgeDto>,
}

impl From<BadgesView> for BadgesResponse {
    fn from(view: BadgesView) -> Self {
        Self {
            primary: view.primary.map(|kind| kind.as_str().to_string()),
            badges: view
                .active
                .into_iter()
                .map(|badge| BadgeDto {
                    kind: badge.kind.as_str().to_string(),
                    detail: badge.detail,
                    valid_until: badge.valid_until.and_then(|at| at.format(&Rfc3339).ok()),
                })
                .collect(),
        }
    }
}
