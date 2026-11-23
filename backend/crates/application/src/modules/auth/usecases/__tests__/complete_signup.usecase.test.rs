use super::*;
use crate::modules::auth::Document;
use crate::modules::auth::TermsVersions;

use crate::modules::auth::{
    MockIdGenerator, MockPendingSignupRepository, MockSecretGenerator, MockSessionRepository,
    MockTermsPolicy, MockTokenHasher, MockUserRepository, User,
};
use crate::shared::MockClock;

use domain::modules::auth::{DocumentVersion, Email, SessionId, SessionPolicy};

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
