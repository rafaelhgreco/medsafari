use std::sync::Arc;

use crate::modules::auth::Principal;
use crate::modules::verification::{DecisionError, DomainRequest, EmailDomainRepository};

const LIMIT: u32 = 100;

/// Pedidos de inclusão de domínio de e-mail institucional, para a equipe decidir.
pub struct ListDomainRequests {
    domains: Arc<dyn EmailDomainRepository>,
}

impl ListDomainRequests {
    pub fn new(domains: Arc<dyn EmailDomainRepository>) -> Self {
        Self { domains }
    }

    pub async fn execute(
        &self,
        principal: &Principal,
    ) -> Result<Vec<DomainRequest>, DecisionError> {
        principal.require_staff()?;
        Ok(self.domains.recent_requests(LIMIT).await?)
    }
}

#[cfg(test)]
#[path = "__tests__/list_domain_requests.usecase.test.rs"]
mod tests;
