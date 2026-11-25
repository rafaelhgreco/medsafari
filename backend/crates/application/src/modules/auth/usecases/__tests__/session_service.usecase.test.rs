use super::*;
use crate::modules::auth::{
    MockIdGenerator, MockSecretGenerator, MockSessionRepository, MockTermsPolicy, MockTokenHasher,
    MockUserRepository, SessionRecord, User,
};
use crate::shared::MockClock;
use domain::modules::auth::DocumentVersion;
use domain::modules::auth::{AccountStatus, SessionId};
use time::{Duration, macros::datetime};
use uuid::Uuid;

const NOW: OffsetDateTime = datetime!(2026-11-18 12:00:00 UTC);

fn versions(termos: &str, privacidade: &str) -> TermsVersions {
    TermsVersions {
        termos: DocumentVersion::new(termos).unwrap(),
        privacidade: DocumentVersion::new(privacidade).unwrap(),
    }
}

fn user_id() -> UserId {
    UserId(Uuid::from_u128(1))
}

fn session_id() -> SessionId {
    SessionId(Uuid::from_u128(2))
}

struct Mocks {
    sessions: MockSessionRepository,
    users: MockUserRepository,
    secrets: MockSecretGenerator,
    hasher: MockTokenHasher,
    ids: MockIdGenerator,
    terms: MockTermsPolicy,
}

impl Mocks {
    fn new() -> Self {
        let mut hasher = MockTokenHasher::new();
        hasher.expect_hash().returning(|value| format!("h:{value}"));
        let mut terms = MockTermsPolicy::new();
        terms.expect_current().returning(|| versions("2", "2"));
        Self {
            sessions: MockSessionRepository::new(),
            users: MockUserRepository::new(),
            secrets: MockSecretGenerator::new(),
            hasher,
            ids: MockIdGenerator::new(),
            terms,
        }
    }

    fn service(self) -> SessionService {
        let mut clock = MockClock::new();
        clock.expect_now().returning(|| NOW);
        SessionService::new(
            Arc::new(self.sessions),
            Arc::new(self.users),
            Arc::new(self.secrets),
            Arc::new(self.hasher),
            Arc::new(clock),
            Arc::new(self.ids),
            Arc::new(self.terms),
            SessionPolicy::default(),
        )
    }
}

fn record(created_at: OffsetDateTime, expires_at: OffsetDateTime) -> SessionRecord {
    SessionRecord {
        id: session_id(),
        user_id: user_id(),
        created_at,
        expires_at,
        account_status: AccountStatus::Ativa,
        is_staff: false,
    }
}

fn principal(terms_pending: bool) -> Principal {
    Principal {
        user_id: user_id(),
        session_id: session_id(),
        terms_pending,
        account_status: AccountStatus::Ativa,
        is_staff: false,
    }
}

#[tokio::test]
async fn ac_23_br_23_issue_stores_hash_and_label_not_the_token() {
    let mut mocks = Mocks::new();
    mocks
        .secrets
        .expect_token()
        .returning(|| "tok123".to_string());
    mocks.ids.expect_uuid().returning(|| Uuid::from_u128(2));
    mocks
        .sessions
        .expect_insert()
        .withf(|session| {
            session.token_hash == "h:tok123"
                && session.label == "Chrome no Windows"
                && session.user_id == UserId(Uuid::from_u128(1))
                && session.created_at == NOW
                && session.expires_at == NOW + Duration::days(30)
        })
        .times(1)
        .returning(|_| Ok(()));

    let issued = mocks
        .service()
        .issue(user_id(), "Chrome no Windows")
        .await
        .unwrap();

    assert_eq!(issued.token, "tok123");
    assert_eq!(issued.expires_at, NOW + Duration::days(30));
}

#[tokio::test]
async fn ac_20_br_10_issued_token_is_not_the_stored_hash() {
    let mut mocks = Mocks::new();
    mocks
        .secrets
        .expect_token()
        .returning(|| "tok123".to_string());
    mocks.ids.expect_uuid().returning(|| Uuid::from_u128(2));
    mocks
        .sessions
        .expect_insert()
        .withf(|session| session.token_hash != "tok123")
        .times(1)
        .returning(|_| Ok(()));

    mocks.service().issue(user_id(), "x").await.unwrap();
}

#[tokio::test]
async fn ac_21_br_11_authenticate_extends_expiry_to_30_days() {
    let mut mocks = Mocks::new();
    let created = NOW - Duration::days(10);
    mocks
        .sessions
        .expect_find_active()
        .withf(|hash, now| hash == "h:tok" && *now == NOW)
        .returning(move |_, _| Ok(Some(record(created, NOW + Duration::days(20)))));
    mocks
        .sessions
        .expect_touch()
        .withf(|id, used, expires| {
            *id == session_id() && *used == NOW && *expires == NOW + Duration::days(30)
        })
        .times(1)
        .returning(|_, _, _| Ok(()));
    mocks
        .users
        .expect_latest_accepted()
        .returning(|_| Ok(Some(versions("2", "2"))));

    let principal = mocks.service().authenticate("tok").await.unwrap();

    assert_eq!(principal.user_id, user_id());
    assert_eq!(principal.session_id, session_id());
}

#[tokio::test]
async fn ac_22_br_11_authenticate_rejects_session_past_90_days() {
    let mut mocks = Mocks::new();
    let created = NOW - Duration::days(91);
    mocks
        .sessions
        .expect_find_active()
        .returning(move |_, _| Ok(Some(record(created, NOW + Duration::days(1)))));

    let result = mocks.service().authenticate("tok").await;

    assert!(matches!(result, Err(SessionError::Unauthenticated)));
}

#[tokio::test]
async fn ac_22_br_11_authenticate_rejects_unknown_token() {
    let mut mocks = Mocks::new();
    mocks
        .sessions
        .expect_find_active()
        .returning(|_, _| Ok(None));

    let result = mocks.service().authenticate("lixo").await;

    assert!(matches!(result, Err(SessionError::Unauthenticated)));
}

async fn authenticate_with_accepted(accepted: Option<TermsVersions>) -> Principal {
    let mut mocks = Mocks::new();
    mocks.sessions.expect_find_active().returning(|_, _| {
        Ok(Some(record(
            NOW - Duration::days(1),
            NOW + Duration::days(29),
        )))
    });
    mocks.sessions.expect_touch().returning(|_, _, _| Ok(()));
    mocks
        .users
        .expect_latest_accepted()
        .returning(move |_| Ok(accepted.clone()));
    mocks.service().authenticate("tok").await.unwrap()
}

#[tokio::test]
async fn ac_26_br_14_principal_flags_terms_pending_when_versions_differ() {
    assert!(
        authenticate_with_accepted(Some(versions("1", "2")))
            .await
            .terms_pending
    );
    assert!(
        authenticate_with_accepted(Some(versions("2", "1")))
            .await
            .terms_pending
    );
    assert!(authenticate_with_accepted(None).await.terms_pending);
}

#[tokio::test]
async fn ac_26_br_14_principal_not_pending_when_versions_match() {
    assert!(
        !authenticate_with_accepted(Some(versions("2", "2")))
            .await
            .terms_pending
    );
}

#[tokio::test]
async fn ac_24_br_12_logout_revokes_only_current_session() {
    let mut mocks = Mocks::new();
    mocks
        .sessions
        .expect_revoke()
        .withf(|id, now| *id == session_id() && *now == NOW)
        .times(1)
        .returning(|_, _| Ok(()));

    mocks.service().logout(&principal(false)).await.unwrap();
}

#[tokio::test]
async fn ac_25_br_12_logout_all_revokes_every_session_of_user() {
    let mut mocks = Mocks::new();
    mocks
        .sessions
        .expect_revoke_all()
        .withf(|id, now| *id == user_id() && *now == NOW)
        .times(1)
        .returning(|_, _| Ok(()));

    mocks.service().logout_all(&principal(false)).await.unwrap();
}

#[tokio::test]
async fn ac_26_br_14_get_returns_email_name_and_pending_flag() {
    let mut mocks = Mocks::new();
    mocks.users.expect_find_by_id().returning(|id| {
        Ok(Some(User {
            id,
            email: domain::modules::auth::Email::parse("ana@exemplo.com").unwrap(),
            display_name: Some("Ana".to_string()),
        }))
    });

    let view = mocks.service().get(&principal(true)).await.unwrap();

    assert_eq!(view.email.as_str(), "ana@exemplo.com");
    assert_eq!(view.display_name.as_deref(), Some("Ana"));
    assert!(view.terms_pending);
    assert_eq!(view.current_terms, versions("2", "2"));
}

#[tokio::test]
async fn ac_55_br_36_authenticate_carries_account_status_and_staff_flag() {
    let mut mocks = Mocks::new();
    mocks.hasher.expect_hash().returning(|v| format!("h:{v}"));
    mocks.sessions.expect_find_active().returning(|_, _| {
        let mut stored = record(NOW - Duration::days(1), NOW + Duration::days(29));
        stored.account_status = AccountStatus::Desativada;
        stored.is_staff = true;
        Ok(Some(stored))
    });
    mocks.sessions.expect_touch().returning(|_, _, _| Ok(()));
    mocks.users.expect_latest_accepted().returning(|_| Ok(None));
    mocks
        .terms
        .expect_current()
        .returning(|| versions("2", "2"));

    let principal = mocks.service().authenticate("tok").await.unwrap();

    assert_eq!(principal.account_status, AccountStatus::Desativada);
    assert!(principal.is_staff);
}
