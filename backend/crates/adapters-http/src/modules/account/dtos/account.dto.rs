use application::modules::account::DeletionOptions;
use serde::{Deserialize, Serialize};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Deserialize, ToSchema)]
pub struct ScheduleDeletionBody {
    /// O e-mail da própria conta, digitado de novo para confirmar.
    pub email_confirmation: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DeletionScheduledResponse {
    /// Quando a exclusão será executada, se o usuário não entrar de novo antes.
    pub deletion_due_at: String,
}

impl DeletionScheduledResponse {
    pub fn new(due: OffsetDateTime) -> Self {
        Self {
            deletion_due_at: due.format(&Rfc3339).unwrap_or_default(),
        }
    }
}

/// Os caminhos que a tela de exclusão oferece antes de apagar a conta.
#[derive(Debug, Serialize, ToSchema)]
pub struct DeletionOptionsResponse {
    pub export: bool,
    pub deactivate: bool,
    pub my_questions: bool,
}

impl From<DeletionOptions> for DeletionOptionsResponse {
    fn from(options: DeletionOptions) -> Self {
        Self {
            export: options.export,
            deactivate: options.deactivate,
            my_questions: options.my_questions,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ExportRequestedResponse {
    pub id: Uuid,
}
