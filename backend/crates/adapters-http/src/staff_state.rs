use std::sync::Arc;

use application::modules::auth::SessionService;
use application::modules::verification::{
    ConfirmFraud, DecideVerification, GetVerificationForReview, ListDomainRequests,
    ListVerificationQueue, RevokeVerification,
};

/// Casos de uso das rotas da equipe: fila, revisão, decisão, revogação e fraude.
pub struct StaffApi {
    pub sessions: Arc<SessionService>,
    pub queue: Arc<ListVerificationQueue>,
    pub review: Arc<GetVerificationForReview>,
    pub decide: Arc<DecideVerification>,
    pub revoke: Arc<RevokeVerification>,
    pub fraud: Arc<ConfirmFraud>,
    pub list_domain_requests: Arc<ListDomainRequests>,
}
