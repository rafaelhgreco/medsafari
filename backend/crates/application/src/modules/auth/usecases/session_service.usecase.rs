//! Sessão: emissão, autenticação com renovação, consulta e logout.

use std::sync::Arc;

use domain::modules::auth::{Email, SessionId, SessionPolicy, UserId};
use time::OffsetDateTime;

use crate::modules::auth::{
    IdGenerator, NewSession, SecretGenerator, SessionRepository, TermsPolicy, TermsVersions,
    TokenHasher, UserRepository,
};
use crate::shared::{Clock, PortError};

#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    #[error("no valid session")]
    Unauthenticated,
    #[error(transparent)]
    Infra(#[from] PortError),
}

/// Sessão recém-criada: o token vai para o cookie, só o hash fica guardado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssuedSession {
    pub token: String,
    pub expires_at: OffsetDateTime,
}

/// Quem está autenticado numa requisição.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Principal {
    pub user_id: UserId,
    pub session_id: SessionId,
    pub terms_pending: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionView {
    pub email: Email,
    pub display_name: Option<String>,
    pub terms_pending: bool,
    pub current_terms: TermsVersions,
}

pub struct SessionService {
    sessions: Arc<dyn SessionRepository>,
    users: Arc<dyn UserRepository>,
    secrets: Arc<dyn SecretGenerator>,
    hasher: Arc<dyn TokenHasher>,
    clock: Arc<dyn Clock>,
    ids: Arc<dyn IdGenerator>,
    terms: Arc<dyn TermsPolicy>,
    policy: SessionPolicy,
}

impl SessionService {
    #[allow(clippy::too_many_arguments)] // injeção manual de portas, sem regra de negócio
    pub fn new(
        sessions: Arc<dyn SessionRepository>,
        users: Arc<dyn UserRepository>,
        secrets: Arc<dyn SecretGenerator>,
        hasher: Arc<dyn TokenHasher>,
        clock: Arc<dyn Clock>,
        ids: Arc<dyn IdGenerator>,
        terms: Arc<dyn TermsPolicy>,
        policy: SessionPolicy,
    ) -> Self {
        Self {
            sessions,
            users,
            secrets,
            hasher,
            clock,
            ids,
            terms,
            policy,
        }
    }

    pub async fn issue(&self, user_id: UserId, label: &str) -> Result<IssuedSession, SessionError> {
        let now = self.clock.now();
        let token = self.secrets.token();
        let expires_at = self.policy.next_expiry(now, now);
        self.sessions
            .insert(NewSession {
                id: SessionId(self.ids.uuid()),
                user_id,
                token_hash: self.hasher.hash(&token),
                label: label.to_string(),
                created_at: now,
                expires_at,
            })
            .await?;
        Ok(IssuedSession { token, expires_at })
    }

    pub async fn authenticate(&self, token: &str) -> Result<Principal, SessionError> {
        let now = self.clock.now();
        let record = self
            .sessions
            .find_active(&self.hasher.hash(token), now)
            .await?
            .ok_or(SessionError::Unauthenticated)?;
        if self
            .policy
            .is_expired(record.created_at, record.expires_at, now)
        {
            return Err(SessionError::Unauthenticated);
        }
        self.sessions
            .touch(
                record.id,
                now,
                self.policy.next_expiry(record.created_at, now),
            )
            .await?;
        let terms_pending = self.terms_pending(record.user_id).await?;
        Ok(Principal {
            user_id: record.user_id,
            session_id: record.id,
            terms_pending,
        })
    }

    pub async fn get(&self, principal: &Principal) -> Result<SessionView, SessionError> {
        let user = self
            .users
            .find_by_id(principal.user_id)
            .await?
            .ok_or(SessionError::Unauthenticated)?;
        Ok(SessionView {
            email: user.email,
            display_name: user.display_name,
            terms_pending: principal.terms_pending,
            current_terms: self.terms.current(),
        })
    }

    pub async fn logout(&self, principal: &Principal) -> Result<(), SessionError> {
        self.sessions
            .revoke(principal.session_id, self.clock.now())
            .await?;
        Ok(())
    }

    pub async fn logout_all(&self, principal: &Principal) -> Result<(), SessionError> {
        self.sessions
            .revoke_all(principal.user_id, self.clock.now())
            .await?;
        Ok(())
    }

    async fn terms_pending(&self, user_id: UserId) -> Result<bool, PortError> {
        let current = self.terms.current();
        Ok(self.users.latest_accepted(user_id).await? != Some(current))
    }
}

#[cfg(test)]
#[path = "__tests__/session_service.usecase.test.rs"]
mod tests;
