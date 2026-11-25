use application::modules::verification::QueueItem;
use serde::Serialize;
use time::format_description::well_known::Rfc3339;
use utoipa::ToSchema;
use uuid::Uuid;

/// Pedido pendente na fila, do mais antigo ao mais novo.
#[derive(Debug, Serialize, ToSchema)]
pub struct QueueItemDto {
    pub id: Uuid,
    pub item_type: String,
    pub submitted_at: String,
    /// Pendente há mais de 7 dias úteis.
    pub overdue: bool,
    /// O CRM já está verificado em outra conta.
    pub crm_conflict: bool,
}

impl From<QueueItem> for QueueItemDto {
    fn from(item: QueueItem) -> Self {
        Self {
            id: item.id,
            item_type: item.item_type.as_str().to_string(),
            submitted_at: item.submitted_at.format(&Rfc3339).unwrap_or_default(),
            overdue: item.overdue,
            crm_conflict: item.crm_conflict,
        }
    }
}
