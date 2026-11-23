//! Fim do cadastro (aceite dos termos que cria a conta) e aceite de nova versão.

use std::sync::Arc;

use domain::modules::auth::DocumentVersion;

use crate::modules::auth::{
    Acceptance, Document, Principal, TermsPolicy, TermsVersions, UserRepository,
};
use crate::shared::{Clock, PortError};

/// Versões aceitas pelo usuário, como chegam da borda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcceptedTerms {
    pub termos: String,
    pub privacidade: String,
}

impl AcceptedTerms {
    /// Confere se as versões enviadas são exatamente as vigentes.
    pub(crate) fn matches(&self, current: &TermsVersions) -> bool {
        DocumentVersion::new(self.termos.as_str()).as_ref() == Ok(&current.termos)
            && DocumentVersion::new(self.privacidade.as_str()).as_ref() == Ok(&current.privacidade)
    }
}

pub(crate) fn acceptances(
    current: &TermsVersions,
    now: time::OffsetDateTime,
    ip: &str,
) -> Vec<Acceptance> {
    vec![
        Acceptance {
            document: Document::Terms,
            version: current.termos.clone(),
            accepted_at: now,
            ip: ip.to_string(),
        },
        Acceptance {
            document: Document::Privacy,
            version: current.privacidade.clone(),
            accepted_at: now,
            ip: ip.to_string(),
        },
    ]
}

#[derive(Debug, thiserror::Error)]
pub enum TermsError {
    #[error("accepted versions differ from the current ones")]
    VersionMismatch,
    #[error(transparent)]
    Infra(#[from] PortError),
}

pub struct AcceptTerms {
    users: Arc<dyn UserRepository>,
    clock: Arc<dyn Clock>,
    terms: Arc<dyn TermsPolicy>,
}

impl AcceptTerms {
    pub fn new(
        users: Arc<dyn UserRepository>,
        clock: Arc<dyn Clock>,
        terms: Arc<dyn TermsPolicy>,
    ) -> Self {
        Self {
            users,
            clock,
            terms,
        }
    }

    pub async fn execute(
        &self,
        principal: &Principal,
        accepted: AcceptedTerms,
        ip: &str,
    ) -> Result<(), TermsError> {
        let current = self.terms.current();
        if !accepted.matches(&current) {
            return Err(TermsError::VersionMismatch);
        }
        self.users
            .record_acceptances(
                principal.user_id,
                acceptances(&current, self.clock.now(), ip),
            )
            .await?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "__tests__/accept_terms.usecase.test.rs"]
mod tests;
