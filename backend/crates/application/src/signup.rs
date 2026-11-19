//! Fim do cadastro (aceite dos termos que cria a conta) e aceite de nova versão.

use std::sync::Arc;

use domain::{DisplayName, DocumentVersion, UserId};

use crate::{
    Acceptance, Clock, Document, IdGenerator, IssuedSession, NewUser, PendingSignupRepository,
    PortError, Principal, SessionError, SessionService, TermsPolicy, TermsVersions, TokenHasher,
    UserRepository,
};

/// Versões aceitas pelo usuário, como chegam da borda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcceptedTerms {
    pub termos: String,
    pub privacidade: String,
}

impl AcceptedTerms {
    /// Confere se as versões enviadas são exatamente as vigentes.
    fn matches(&self, current: &TermsVersions) -> bool {
        DocumentVersion::new(self.termos.as_str()).as_ref() == Ok(&current.termos)
            && DocumentVersion::new(self.privacidade.as_str()).as_ref() == Ok(&current.privacidade)
    }
}

fn acceptances(current: &TermsVersions, now: time::OffsetDateTime, ip: &str) -> Vec<Acceptance> {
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
mod tests {
    use super::*;
    use crate::{
        MockClock, MockIdGenerator, MockPendingSignupRepository, MockSecretGenerator,
        MockSessionRepository, MockTermsPolicy, MockTokenHasher, MockUserRepository, User,
    };
    use domain::{DocumentVersion, Email, SessionId, SessionPolicy};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use time::{Duration, OffsetDateTime, macros::datetime};
    use uuid::Uuid;

    const NOW: OffsetDateTime = datetime!(2026-11-18 12:00:00 UTC);

    fn email() -> Email {
        Email::parse("ana@exemplo.com").unwrap()
    }

    fn versions(termos: &str, privacidade: &str) -> TermsVersions {
        TermsVersions {
            termos: DocumentVersion::new(termos).unwrap(),
            privacidade: DocumentVersion::new(privacidade).unwrap(),
        }
    }

    fn accepted(termos: &str, privacidade: &str) -> AcceptedTerms {
        AcceptedTerms {
            termos: termos.to_string(),
            privacidade: privacidade.to_string(),
        }
    }

    fn created_user(email: Email) -> User {
        User {
            id: UserId(Uuid::from_u128(5)),
            email,
            display_name: None,
        }
    }

    struct Parts {
        pending: MockPendingSignupRepository,
        users: MockUserRepository,
        sessions: MockSessionRepository,
    }

    impl Parts {
        fn new() -> Self {
            Self {
                pending: MockPendingSignupRepository::new(),
                users: MockUserRepository::new(),
                sessions: MockSessionRepository::new(),
            }
        }

        fn complete(self) -> CompleteSignup {
            let (users, hasher, clock, terms, ids) = shared(self.users);
            let mut secrets = MockSecretGenerator::new();
            secrets.expect_token().returning(|| "stok".to_string());
            let sessions = Arc::new(SessionService::new(
                Arc::new(self.sessions),
                users.clone(),
                Arc::new(secrets),
                hasher.clone(),
                clock.clone(),
                ids.clone(),
                terms.clone(),
                SessionPolicy::default(),
            ));
            CompleteSignup::new(
                Arc::new(self.pending),
                users,
                sessions,
                ids,
                hasher,
                clock,
                terms,
            )
        }
    }

    #[allow(clippy::type_complexity)]
    fn shared(
        users: MockUserRepository,
    ) -> (
        Arc<MockUserRepository>,
        Arc<MockTokenHasher>,
        Arc<MockClock>,
        Arc<MockTermsPolicy>,
        Arc<MockIdGenerator>,
    ) {
        let mut hasher = MockTokenHasher::new();
        hasher.expect_hash().returning(|value| format!("h:{value}"));
        let mut clock = MockClock::new();
        clock.expect_now().returning(|| NOW);
        let mut terms = MockTermsPolicy::new();
        terms.expect_current().returning(|| versions("2", "2"));
        let mut ids = MockIdGenerator::new();
        ids.expect_uuid().returning(|| Uuid::from_u128(5));
        (
            Arc::new(users),
            Arc::new(hasher),
            Arc::new(clock),
            Arc::new(terms),
            Arc::new(ids),
        )
    }

    #[tokio::test]
    async fn ac_15_br_01_signup_creates_user_acceptances_and_session() {
        let mut parts = Parts::new();
        parts
            .pending
            .expect_consume()
            .withf(|hash, now| hash == "h:signup-tok" && *now == NOW)
            .times(1)
            .returning(|_, _| Ok(Some(email())));
        parts
            .users
            .expect_create_with_acceptances()
            .withf(|user, acceptances| {
                user.email.as_str() == "ana@exemplo.com"
                    && user.id == UserId(Uuid::from_u128(5))
                    && user.verified_at == NOW
                    && acceptances.len() == 2
            })
            .times(1)
            .returning(|user, _| Ok(created_user(user.email)));
        parts
            .sessions
            .expect_insert()
            .withf(|session| {
                session.user_id == UserId(Uuid::from_u128(5))
                    && session.id == SessionId(Uuid::from_u128(5))
                    && session.label == "Chrome"
            })
            .times(1)
            .returning(|_| Ok(()));

        let session = parts
            .complete()
            .execute("signup-tok", accepted("2", "2"), None, "1.2.3.4", "Chrome")
            .await
            .unwrap();

        assert_eq!(session.token, "stok");
        assert_eq!(session.expires_at, NOW + Duration::days(30));
    }

    #[tokio::test]
    async fn ac_15_br_13_acceptance_records_version_time_and_ip_for_both_documents() {
        let mut parts = Parts::new();
        parts
            .pending
            .expect_consume()
            .returning(|_, _| Ok(Some(email())));
        parts
            .users
            .expect_create_with_acceptances()
            .withf(|_, acceptances| {
                let terms = acceptances.iter().find(|a| a.document == Document::Terms);
                let privacy = acceptances.iter().find(|a| a.document == Document::Privacy);
                matches!((terms, privacy), (Some(t), Some(p))
                    if t.version.as_str() == "2"
                        && p.version.as_str() == "2"
                        && t.accepted_at == NOW
                        && p.accepted_at == NOW
                        && t.ip == "1.2.3.4"
                        && p.ip == "1.2.3.4")
            })
            .times(1)
            .returning(|user, _| Ok(created_user(user.email)));
        parts.sessions.expect_insert().returning(|_| Ok(()));

        parts
            .complete()
            .execute("signup-tok", accepted("2", "2"), None, "1.2.3.4", "Chrome")
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn ac_16_br_21_no_signup_token_means_no_user() {
        let mut parts = Parts::new();
        parts.pending.expect_consume().returning(|_, _| Ok(None));

        let result = parts
            .complete()
            .execute(
                "desconhecido",
                accepted("2", "2"),
                None,
                "1.2.3.4",
                "Chrome",
            )
            .await;

        assert!(matches!(result, Err(SignupError::Gone)));
    }

    #[tokio::test]
    async fn ac_17_br_13_mismatched_version_creates_nothing_and_keeps_token() {
        let parts = Parts::new();

        let result = parts
            .complete()
            .execute("signup-tok", accepted("1", "2"), None, "1.2.3.4", "Chrome")
            .await;

        assert!(matches!(result, Err(SignupError::VersionMismatch)));
    }

    #[tokio::test]
    async fn ac_18_br_22_expired_signup_token_is_gone() {
        let mut parts = Parts::new();
        parts
            .pending
            .expect_consume()
            .withf(|_, now| *now == NOW)
            .times(1)
            .returning(|_, _| Ok(None));

        let result = parts
            .complete()
            .execute("vencido", accepted("2", "2"), None, "1.2.3.4", "Chrome")
            .await;

        assert!(matches!(result, Err(SignupError::Gone)));
    }

    #[tokio::test]
    async fn ac_19_br_15_signup_without_display_name_is_valid() {
        let mut parts = Parts::new();
        parts
            .pending
            .expect_consume()
            .returning(|_, _| Ok(Some(email())));
        parts
            .users
            .expect_create_with_acceptances()
            .withf(|user, _| user.display_name.is_none())
            .times(1)
            .returning(|user, _| Ok(created_user(user.email)));
        parts.sessions.expect_insert().returning(|_| Ok(()));

        let result = parts
            .complete()
            .execute(
                "signup-tok",
                accepted("2", "2"),
                Some("   "),
                "1.2.3.4",
                "Chrome",
            )
            .await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn ac_19_br_15_display_name_over_80_chars_is_rejected_before_consuming() {
        let parts = Parts::new();
        let name = "a".repeat(81);

        let result = parts
            .complete()
            .execute(
                "signup-tok",
                accepted("2", "2"),
                Some(&name),
                "1.2.3.4",
                "Chrome",
            )
            .await;

        assert!(matches!(result, Err(SignupError::InvalidDisplayName)));
    }

    #[tokio::test]
    async fn ac_15_br_01_second_use_of_signup_token_is_gone() {
        let mut parts = Parts::new();
        let calls = AtomicUsize::new(0);
        parts
            .pending
            .expect_consume()
            .returning(move |_, _| Ok((calls.fetch_add(1, Ordering::SeqCst) == 0).then(email)));
        parts
            .users
            .expect_create_with_acceptances()
            .times(1)
            .returning(|user, _| Ok(created_user(user.email)));
        parts.sessions.expect_insert().returning(|_| Ok(()));
        let service = parts.complete();

        let first = service
            .execute("signup-tok", accepted("2", "2"), None, "1.2.3.4", "Chrome")
            .await;
        let second = service
            .execute("signup-tok", accepted("2", "2"), None, "1.2.3.4", "Chrome")
            .await;

        assert!(first.is_ok());
        assert!(matches!(second, Err(SignupError::Gone)));
    }

    fn accept_service(users: MockUserRepository) -> AcceptTerms {
        let (users, _, clock, terms, _) = shared(users);
        AcceptTerms::new(users, clock, terms)
    }

    fn principal() -> Principal {
        Principal {
            user_id: UserId(Uuid::from_u128(1)),
            session_id: SessionId(Uuid::from_u128(2)),
            terms_pending: true,
        }
    }

    #[tokio::test]
    async fn ac_27_br_14_accept_terms_records_current_versions() {
        let mut users = MockUserRepository::new();
        users
            .expect_record_acceptances()
            .withf(|id, acceptances| {
                *id == UserId(Uuid::from_u128(1))
                    && acceptances.len() == 2
                    && acceptances.iter().all(|a| {
                        a.version.as_str() == "2" && a.accepted_at == NOW && a.ip == "9.9.9.9"
                    })
            })
            .times(1)
            .returning(|_, _| Ok(()));

        accept_service(users)
            .execute(&principal(), accepted("2", "2"), "9.9.9.9")
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn ac_27_br_13_accept_terms_rejects_old_version() {
        let result = accept_service(MockUserRepository::new())
            .execute(&principal(), accepted("2", "1"), "9.9.9.9")
            .await;

        assert!(matches!(result, Err(TermsError::VersionMismatch)));
    }
}
