use application::modules::verification::ItemStatus;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

/// Situação de um item verificável do usuário.
#[derive(Debug, Serialize, ToSchema)]
pub struct VerificationItemDto {
    /// `matricula`, `crm`, `especialista`, `residencia` ou `pos`.
    pub item_type: String,
    pub item_id: Uuid,
    /// `nao_enviado`, `pendente`, `aprovado`, `recusado` ou `revogado`.
    pub status: String,
    /// Motivo da revogação, quando houver.
    pub reason: Option<String>,
    /// Motivo da recusa, escolhido de uma lista.
    pub rejection: Option<String>,
    pub can_resubmit: bool,
}

impl From<ItemStatus> for VerificationItemDto {
    fn from(item: ItemStatus) -> Self {
        Self {
            item_type: item.item_type.as_str().to_string(),
            item_id: item.item_id,
            status: item.status.as_str().to_string(),
            reason: item.reason,
            rejection: item.rejection.map(|reason| reason.as_str().to_string()),
            can_resubmit: item.can_resubmit,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SubmittedVerificationResponse {
    pub id: Uuid,
}

/// Formulário `multipart/form-data` do envio de comprovante.
#[derive(Debug, ToSchema)]
pub struct SubmitVerificationForm {
    pub item_type: String,
    pub item_id: Uuid,
    /// Data de emissão (RFC 3339); obrigatória para residência.
    pub issued_at: Option<String>,
    /// PDF, JPG ou PNG de até 5 MB.
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
}
