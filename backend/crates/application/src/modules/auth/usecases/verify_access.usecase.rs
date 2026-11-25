//! Confirmação do acesso por link ou código: cria a sessão ou pede o aceite dos termos.

use std::sync::Arc;

use domain::modules::auth::{AccessCode, AccountStatus, Email};
use time::{Duration, OffsetDateTime};

use crate::AuthSettings;
use crate::modules::auth::usecases::request_access_usecase::code_hash_input;
use crate::modules::auth::{
    CodeOutcome, ConsumeOutcome, IssuedSession, LoginRequestRepository, PendingSignupRepository,
    SecretGenerator, SessionError, SessionService, TermsPolicy, TermsVersions, TokenHasher,
    UserRepository,
};
use crate::shared::{Clock, PortError};

/// O que o usuário apresentou: o token do link ou o e-mail com o código.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Credential {
    Token(String),
    Code { email: String, code: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerifyOutcome {
    Authenticated(IssuedSession),
    /// E-mail confirmado, mas sem conta: falta aceitar os termos para criá-la.
    TermsRequired {
        signup_token: String,
        expires_at: OffsetDateTime,
        terms: TermsVersions,
    },
}

#[derive(Debug, thiserror::Error)]
pub enum VerifyError {
    #[error("access already used, expired or invalidated")]
    Gone,
    #[error("wrong code, {remaining} attempts remaining")]
    WrongCode { remaining: u8 },
    #[error("malformed code")]
    InvalidCode,
    #[error("invalid email")]
    InvalidEmail,
    #[error("too many code attempts from this address")]
    TooManyAttempts,
    #[error("the account is suspended")]
    AccountSuspended,
    #[error(transparent)]
    Infra(#[from] PortError),
}

impl From<SessionError> for VerifyError {
    fn from(error: SessionError) -> Self {
        match error {
            SessionError::Infra(port) => Self::Infra(port),
            SessionError::Unauthenticated => Self::Infra(PortError::Infra(
                "unexpected unauthenticated session".into(),
            )),
        }
    }
}

pub struct VerifyAccess {
    requests: Arc<dyn LoginRequestRepository>,
    pending: Arc<dyn PendingSignupRepository>,
    users: Arc<dyn UserRepository>,
    sessions: Arc<SessionService>,
    secrets: Arc<dyn SecretGenerator>,
    hasher: Arc<dyn TokenHasher>,
    clock: Arc<dyn Clock>,
    terms: Arc<dyn TermsPolicy>,
    settings: AuthSettings,
}

impl VerifyAccess {
    #[allow(clippy::too_many_arguments)] // injeção manual de portas, sem regra de negócio
    pub fn new(
        requests: Arc<dyn LoginRequestRepository>,
        pending: Arc<dyn PendingSignupRepository>,
        users: Arc<dyn UserRepository>,
        sessions: Arc<SessionService>,
        secrets: Arc<dyn SecretGenerator>,
        hasher: Arc<dyn TokenHasher>,
        clock: Arc<dyn Clock>,
        terms: Arc<dyn TermsPolicy>,
        settings: AuthSettings,
    ) -> Self {
        Self {
            requests,
            pending,
            users,
            sessions,
            secrets,
            hasher,
            clock,
            terms,
            settings,
        }
    }

    pub async fn execute(
        &self,
        credential: Credential,
        ip: &str,
        label: &str,
    ) -> Result<VerifyOutcome, VerifyError> {
        let email = match credential {
            Credential::Token(token) => self.consume_token(&token).await?,
            Credential::Code { email, code } => self.consume_code(&email, &code, ip).await?,
        };
        self.after_confirmation(email, label).await
    }

    async fn consume_token(&self, token: &str) -> Result<Email, VerifyError> {
        let outcome = self
            .requests
            .consume_by_token(&self.hasher.hash(token), self.clock.now())
            .await?;
        match outcome {
            ConsumeOutcome::Consumed(email) => Ok(email),
            ConsumeOutcome::Gone => Err(VerifyError::Gone),
        }
    }

    async fn consume_code(&self, email: &str, code: &str, ip: &str) -> Result<Email, VerifyError> {
        let email = Email::parse(email).map_err(|_| VerifyError::InvalidEmail)?;
        let code = AccessCode::parse(code).map_err(|_| VerifyError::InvalidCode)?;
        let now = self.clock.now();

        let recent = self
            .requests
            .count_code_attempts_by_ip_since(ip, now - Duration::hours(1))
            .await?;
        if recent >= self.settings.ip_code_attempts_per_hour {
            return Err(VerifyError::TooManyAttempts);
        }
        self.requests.log_code_attempt(ip, now).await?;

        let hash = self.hasher.hash(&code_hash_input(&email, code.as_str()));
        match self
            .requests
            .verify_code(&email, &hash, now, self.settings.max_code_attempts)
            .await?
        {
            CodeOutcome::Consumed => Ok(email),
            CodeOutcome::Wrong { remaining } => Err(VerifyError::WrongCode { remaining }),
            CodeOutcome::Gone => Err(VerifyError::Gone),
        }
    }

    async fn after_confirmation(
        &self,
        email: Email,
        label: &str,
    ) -> Result<VerifyOutcome, VerifyError> {
        if let Some(user) = self.users.find_by_email(&email).await? {
            match self.users.find_account_status(user.id).await? {
                Some(AccountStatus::Suspensa) => return Err(VerifyError::AccountSuspended),
                Some(AccountStatus::ExclusaoAgendada) => {
                    self.users.cancel_scheduled_deletion(user.id).await?;
                }
                _ => {}
            }
            let session = self.sessions.issue(user.id, label).await?;
            return Ok(VerifyOutcome::Authenticated(session));
        }
        let now = self.clock.now();
        let signup_token = self.secrets.token();
        let expires_at = now + Duration::minutes(i64::from(self.settings.signup_valid_minutes));
        self.pending
            .insert(&email, &self.hasher.hash(&signup_token), expires_at)
            .await?;
        Ok(VerifyOutcome::TermsRequired {
            signup_token,
            expires_at,
            terms: self.terms.current(),
        })
    }
}

#[cfg(test)]
#[path = "__tests__/verify_access.usecase.test.rs"]
mod tests;
