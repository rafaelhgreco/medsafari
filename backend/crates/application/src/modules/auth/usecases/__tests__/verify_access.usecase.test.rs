use super::*;
use crate::modules::auth::{
    MockIdGenerator, MockLoginRequestRepository, MockPendingSignupRepository, MockSecretGenerator,
    MockSessionRepository, MockTermsPolicy, MockTokenHasher, MockUserRepository, User,
};
use crate::shared::MockClock;
use domain::modules::auth::{AccountStatus, DocumentVersion, Email, SessionPolicy, UserId};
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
    fn with_existing_user(self) -> Self {
        self.with_existing_user_in(AccountStatus::Ativa)
    }

    fn with_existing_user_in(mut self, status: AccountStatus) -> Self {
        self.users
            .expect_find_by_email()
            .returning(|_| Ok(Some(user())));
        self.users
            .expect_find_account_status()
            .returning(move |_| Ok(Some(status)));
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

fn token_ok(mocks: &mut Mocks) {
    mocks
        .requests
        .expect_consume_by_token()
        .returning(|_, _| Ok(ConsumeOutcome::Consumed(email())));
}

#[tokio::test]
async fn ac_58_br_37_verify_cancels_scheduled_deletion() {
    let mut mocks = Mocks::new().with_existing_user_in(AccountStatus::ExclusaoAgendada);
    token_ok(&mut mocks);
    mocks
        .users
        .expect_cancel_scheduled_deletion()
        .withf(|id| *id == UserId(Uuid::from_u128(1)))
        .times(1)
        .returning(|_| Ok(()));

    let outcome = mocks
        .service()
        .execute(Credential::Token("tok".into()), "1.2.3.4", "Chrome")
        .await
        .unwrap();

    assert!(matches!(outcome, VerifyOutcome::Authenticated(_)));
}

#[tokio::test]
async fn br_35_verify_refuses_suspended_account() {
    let mut mocks = Mocks::new().with_existing_user_in(AccountStatus::Suspensa);
    token_ok(&mut mocks);

    let result = mocks
        .service()
        .execute(Credential::Token("tok".into()), "1.2.3.4", "Chrome")
        .await;

    assert!(matches!(result, Err(VerifyError::AccountSuspended)));
}

#[tokio::test]
async fn ac_55_br_36_verify_keeps_deactivated_account_and_issues_session() {
    let mut mocks = Mocks::new().with_existing_user_in(AccountStatus::Desativada);
    token_ok(&mut mocks);
    mocks.users.expect_cancel_scheduled_deletion().never();

    let outcome = mocks
        .service()
        .execute(Credential::Token("tok".into()), "1.2.3.4", "Chrome")
        .await
        .unwrap();

    assert!(matches!(outcome, VerifyOutcome::Authenticated(_)));
}
