//! Confirmação do acesso por link ou código: cria a sessão ou pede o aceite dos termos.

use std::sync::Arc;

use domain::{AccessCode, Email};
use time::{Duration, OffsetDateTime};

use crate::request_access::code_hash_input;
use crate::{
    AuthSettings, Clock, CodeOutcome, ConsumeOutcome, IssuedSession, LoginRequestRepository,
    PendingSignupRepository, PortError, SecretGenerator, SessionError, SessionService, TermsPolicy,
    TermsVersions, TokenHasher, UserRepository,
};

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
mod tests {
    use super::*;
    use crate::{
        MockClock, MockIdGenerator, MockLoginRequestRepository, MockPendingSignupRepository,
        MockSecretGenerator, MockSessionRepository, MockTermsPolicy, MockTokenHasher,
        MockUserRepository, User,
    };
    use domain::{DocumentVersion, Email, SessionPolicy, UserId};
    use time::{Duration, macros::datetime};
    use uuid::Uuid;

    const NOW: OffsetDateTime = datetime!(2026-11-18 12:00:00 UTC);

    fn email() -> Email {
        Email::parse("ana@exemplo.com").unwrap()
    }

    fn versions() -> TermsVersions {
        TermsVersions {
            termos: DocumentVersion::new("2").unwrap(),
            privacidade: DocumentVersion::new("2").unwrap(),
        }
    }

    fn user() -> User {
        User {
            id: UserId(Uuid::from_u128(1)),
            email: email(),
            display_name: None,
        }
    }

    struct Mocks {
        requests: MockLoginRequestRepository,
        pending: MockPendingSignupRepository,
        users: MockUserRepository,
        sessions: MockSessionRepository,
    }

    impl Mocks {
        fn new() -> Self {
            Self {
                requests: MockLoginRequestRepository::new(),
                pending: MockPendingSignupRepository::new(),
                users: MockUserRepository::new(),
                sessions: MockSessionRepository::new(),
            }
        }

        /// Conta existente e sessão emitida.
        fn with_existing_user(mut self) -> Self {
            self.users
                .expect_find_by_email()
                .returning(|_| Ok(Some(user())));
            self.sessions.expect_insert().returning(|_| Ok(()));
            self
        }

        fn service(self) -> VerifyAccess {
            let mut clock = MockClock::new();
            clock.expect_now().returning(|| NOW);
            let mut hasher = MockTokenHasher::new();
            hasher.expect_hash().returning(|value| format!("h:{value}"));
            let mut secrets = MockSecretGenerator::new();
            secrets.expect_token().returning(|| "stok".to_string());
            let mut ids = MockIdGenerator::new();
            ids.expect_uuid().returning(|| Uuid::from_u128(2));
            let mut terms = MockTermsPolicy::new();
            terms.expect_current().returning(versions);
            let clock = Arc::new(clock);
            let hasher = Arc::new(hasher);
            let secrets = Arc::new(secrets);
            let terms = Arc::new(terms);
            let users = Arc::new(self.users);
            let sessions = Arc::new(SessionService::new(
                Arc::new(self.sessions),
                users.clone(),
                secrets.clone(),
                hasher.clone(),
                clock.clone(),
                Arc::new(ids),
                terms.clone(),
                SessionPolicy::default(),
            ));
            VerifyAccess::new(
                Arc::new(self.requests),
                Arc::new(self.pending),
                users,
                sessions,
                secrets,
                hasher,
                clock,
                terms,
                AuthSettings::default(),
            )
        }
    }

    fn code(email: &str, code: &str) -> Credential {
        Credential::Code {
            email: email.to_string(),
            code: code.to_string(),
        }
    }

    #[tokio::test]
    async fn ac_08_br_03_token_for_existing_user_issues_session() {
        let mut mocks = Mocks::new().with_existing_user();
        mocks
            .requests
            .expect_consume_by_token()
            .withf(|hash, now| hash == "h:tok" && *now == NOW)
            .times(1)
            .returning(|_, _| Ok(ConsumeOutcome::Consumed(email())));

        let outcome = mocks
            .service()
            .execute(Credential::Token("tok".into()), "1.2.3.4", "Chrome")
            .await
            .unwrap();

        assert_eq!(
            outcome,
            VerifyOutcome::Authenticated(IssuedSession {
                token: "stok".to_string(),
                expires_at: NOW + Duration::days(30),
            })
        );
    }

    #[tokio::test]
    async fn ac_09_br_03_code_for_existing_user_issues_session() {
        let mut mocks = Mocks::new().with_existing_user();
        mocks
            .requests
            .expect_count_code_attempts_by_ip_since()
            .returning(|_, _| Ok(0));
        mocks
            .requests
            .expect_log_code_attempt()
            .returning(|_, _| Ok(()));
        mocks
            .requests
            .expect_verify_code()
            .withf(|email, hash, now, max| {
                email.as_str() == "ana@exemplo.com"
                    && hash == "h:ana@exemplo.com:483920"
                    && *now == NOW
                    && *max == 5
            })
            .times(1)
            .returning(|_, _, _, _| Ok(CodeOutcome::Consumed));

        let outcome = mocks
            .service()
            .execute(code("Ana@Exemplo.com", "483920"), "1.2.3.4", "Chrome")
            .await
            .unwrap();

        assert!(matches!(outcome, VerifyOutcome::Authenticated(_)));
    }

    #[tokio::test]
    async fn ac_10_br_06_gone_when_token_already_consumed() {
        let mut mocks = Mocks::new();
        mocks
            .requests
            .expect_consume_by_token()
            .times(1)
            .returning(|_, _| Ok(ConsumeOutcome::Gone));

        let result = mocks
            .service()
            .execute(Credential::Token("tok".into()), "1.2.3.4", "Chrome")
            .await;

        assert!(matches!(result, Err(VerifyError::Gone)));
    }

    #[tokio::test]
    async fn ac_13_br_20_token_is_consumed_once_per_execute() {
        let mut mocks = Mocks::new().with_existing_user();
        mocks
            .requests
            .expect_consume_by_token()
            .times(1)
            .returning(|_, _| Ok(ConsumeOutcome::Consumed(email())));

        mocks
            .service()
            .execute(Credential::Token("tok".into()), "1.2.3.4", "Chrome")
            .await
            .unwrap();
    }

    fn code_mocks(outcome: CodeOutcome) -> Mocks {
        let mut mocks = Mocks::new();
        mocks
            .requests
            .expect_count_code_attempts_by_ip_since()
            .returning(|_, _| Ok(0));
        mocks
            .requests
            .expect_log_code_attempt()
            .returning(|_, _| Ok(()));
        mocks
            .requests
            .expect_verify_code()
            .returning(move |_, _, _, _| Ok(outcome.clone()));
        mocks
    }

    #[tokio::test]
    async fn ac_11_br_06_gone_when_request_expired() {
        let mocks = code_mocks(CodeOutcome::Gone);

        let result = mocks
            .service()
            .execute(code("ana@exemplo.com", "483920"), "1.2.3.4", "Chrome")
            .await;

        assert!(matches!(result, Err(VerifyError::Gone)));
    }

    #[tokio::test]
    async fn ac_12_br_07_wrong_code_reports_remaining_attempts() {
        let mocks = code_mocks(CodeOutcome::Wrong { remaining: 2 });

        let result = mocks
            .service()
            .execute(code("ana@exemplo.com", "000000"), "1.2.3.4", "Chrome")
            .await;

        assert!(matches!(
            result,
            Err(VerifyError::WrongCode { remaining: 2 })
        ));
    }

    #[tokio::test]
    async fn ac_12_br_07_fifth_wrong_code_is_gone_even_with_right_code() {
        let mocks = code_mocks(CodeOutcome::Gone);

        let result = mocks
            .service()
            .execute(code("ana@exemplo.com", "483920"), "1.2.3.4", "Chrome")
            .await;

        assert!(matches!(result, Err(VerifyError::Gone)));
    }

    #[tokio::test]
    async fn ac_12_br_07_malformed_code_is_invalid_without_counting() {
        let mocks = Mocks::new();

        let result = mocks
            .service()
            .execute(code("ana@exemplo.com", "abc"), "1.2.3.4", "Chrome")
            .await;

        assert!(matches!(result, Err(VerifyError::InvalidCode)));
    }

    #[tokio::test]
    async fn ac_12_br_24_invalid_email_on_code_path_is_rejected() {
        let mocks = Mocks::new();

        let result = mocks
            .service()
            .execute(code("sem-arroba", "483920"), "1.2.3.4", "Chrome")
            .await;

        assert!(matches!(result, Err(VerifyError::InvalidEmail)));
    }

    #[tokio::test]
    async fn ac_14_br_09_code_attempt_above_ip_limit_is_rejected_before_checking() {
        let mut mocks = Mocks::new();
        mocks
            .requests
            .expect_count_code_attempts_by_ip_since()
            .withf(|ip, since| ip == "1.2.3.4" && *since == NOW - Duration::hours(1))
            .returning(|_, _| Ok(30));

        let result = mocks
            .service()
            .execute(code("ana@exemplo.com", "483920"), "1.2.3.4", "Chrome")
            .await;

        assert!(matches!(result, Err(VerifyError::TooManyAttempts)));
    }

    #[tokio::test]
    async fn ac_15_br_21_unknown_email_returns_terms_required_without_creating_user() {
        let mut mocks = Mocks::new();
        mocks
            .requests
            .expect_consume_by_token()
            .returning(|_, _| Ok(ConsumeOutcome::Consumed(email())));
        mocks.users.expect_find_by_email().returning(|_| Ok(None));
        mocks
            .pending
            .expect_insert()
            .withf(|email, hash, expires_at| {
                email.as_str() == "ana@exemplo.com"
                    && hash == "h:stok"
                    && *expires_at == NOW + Duration::minutes(15)
            })
            .times(1)
            .returning(|_, _, _| Ok(()));

        let outcome = mocks
            .service()
            .execute(Credential::Token("tok".into()), "1.2.3.4", "Chrome")
            .await
            .unwrap();

        assert_eq!(
            outcome,
            VerifyOutcome::TermsRequired {
                signup_token: "stok".to_string(),
                expires_at: NOW + Duration::minutes(15),
                terms: versions(),
            }
        );
    }
}
