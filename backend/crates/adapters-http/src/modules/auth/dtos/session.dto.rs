use serde::Serialize;
use utoipa::ToSchema;

use crate::modules::auth::dtos::TermsDto;

/// Dados da sessão atual. O identificador interno do usuário nunca aparece aqui.
#[derive(Debug, Serialize, ToSchema)]
pub struct SessionResponse {
    pub email: String,
    pub display_name: Option<String>,
    pub terms_pending: bool,
    /// `ativa`, `desativada`, `exclusao_agendada` ou `suspensa`.
    pub account_status: String,
    pub is_staff: bool,
    pub current_terms: TermsDto,
}
