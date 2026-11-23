//! Fim do cadastro (aceite dos termos que cria a conta) e aceite de nova versão.

use std::sync::Arc;

use domain::modules::auth::{DisplayName, UserId};

use crate::modules::auth::usecases::accept_terms_usecase::{AcceptedTerms, acceptances};
use crate::modules::auth::{
    IdGenerator, IssuedSession, NewUser, PendingSignupRepository, SessionError, SessionService,
    TermsPolicy, TokenHasher, UserRepository,
};
use crate::shared::{Clock, PortError};

#[derive(Debug, thiserror::Error)]
pub enum SignupError {
    #[error("signup token unknown, used or expired")]
    Gone,
    #[error("accepted versions differ from the current ones")]
    VersionMismatch,
    #[error("invalid display name")]
    InvalidDisplayName,
    #[error(transparent)]
    Infra(#[from] PortError),
}

impl From<SessionError> for SignupError {
    fn from(error: SessionError) -> Self {
        match error {
            SessionError::Infra(port) => Self::Infra(port),
            SessionError::Unauthenticated => Self::Infra(PortError::Infra(
                "unexpected unauthenticated session".into(),
            )),
        }
    }
}

pub struct CompleteSignup {
    pending: Arc<dyn PendingSignupRepository>,
    users: Arc<dyn UserRepository>,
    sessions: Arc<SessionService>,
    ids: Arc<dyn IdGenerator>,
    hasher: Arc<dyn TokenHasher>,
    clock: Arc<dyn Clock>,
    terms: Arc<dyn TermsPolicy>,
}

impl CompleteSignup {
    pub fn new(
        pending: Arc<dyn PendingSignupRepository>,
        users: Arc<dyn UserRepository>,
        sessions: Arc<SessionService>,
        ids: Arc<dyn IdGenerator>,
        hasher: Arc<dyn TokenHasher>,
        clock: Arc<dyn Clock>,
        terms: Arc<dyn TermsPolicy>,
    ) -> Self {
        Self {
            pending,
            users,
            sessions,
            ids,
            hasher,
            clock,
            terms,
        }
    }

    /// Valida versões e nome antes de consumir o token, para que um erro de
    /// preenchimento não gaste o cadastro pendente.
    pub async fn execute(
        &self,
        signup_token: &str,
        accepted: AcceptedTerms,
        display_name: Option<&str>,
        ip: &str,
        label: &str,
    ) -> Result<IssuedSession, SignupError> {
        let current = self.terms.current();
        if !accepted.matches(&current) {
            return Err(SignupError::VersionMismatch);
        }
        let display_name = DisplayName::parse_optional(display_name)
            .map_err(|_| SignupError::InvalidDisplayName)?;

        let now = self.clock.now();
        let email = self
            .pending
            .consume(&self.hasher.hash(signup_token), now)
            .await?
            .ok_or(SignupError::Gone)?;
        let user = self
            .users
            .create_with_acceptances(
                NewUser {
                    id: UserId(self.ids.uuid()),
                    email,
                    display_name: display_name.map(|name| name.as_str().to_string()),
                    verified_at: now,
                },
                acceptances(&current, now, ip),
            )
            .await?;
        Ok(self.sessions.issue(user.id, label).await?)
    }
}

#[cfg(test)]
#[path = "__tests__/complete_signup.usecase.test.rs"]
mod tests;
