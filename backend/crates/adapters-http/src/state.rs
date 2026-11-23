use std::sync::Arc;

use application::modules::auth::{
    AcceptTerms, CompleteSignup, RequestAccess, SessionService, VerifyAccess,
};
use application::modules::progress::{RecordAttempt, SyncProgress};

/// Casos de uso expostos pelas rotas de acesso, sessão e progresso.
pub struct AuthApi {
    pub request_access: Arc<RequestAccess>,
    pub verify: Arc<VerifyAccess>,
    pub signup: Arc<CompleteSignup>,
    pub sessions: Arc<SessionService>,
    pub accept_terms: Arc<AcceptTerms>,
    pub sync: Arc<SyncProgress>,
    pub record: Arc<RecordAttempt>,
    /// Cabeçalho de proxy confiável que carrega o IP do cliente, se houver.
    pub client_ip_header: Option<String>,
}
