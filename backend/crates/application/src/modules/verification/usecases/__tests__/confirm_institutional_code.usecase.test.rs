use super::*;
use crate::AuthSettings;
use crate::modules::auth::{MockIdGenerator, MockTokenHasher, MockUserRepository, Principal, User};
use crate::modules::badges::{GrantBadgesForVerification, MockBadgeRepository};
use crate::modules::notifications::{
    DispatchNotification, MockAccountMailer, MockNotificationRepository,
};
use crate::modules::profile::{MockProfileRepository, StoredProfile};
use crate::modules::verification::{
    MockInstitutionalEmailChallengeRepository, MockVerificationRepository, VerificationAppError,
};
use crate::shared::MockClock;
use domain::modules::auth::{AccountStatus, Email, SessionId, UserId};
use domain::modules::notifications::NotificationKind;
use domain::modules::profile::{AcademicYear, Profile};
use domain::modules::verification::{
    InstitutionalEmailChallenge, VerificationItemType, VerificationMethod, VerificationStatus,
};
use std::sync::Arc;
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

const NOW: OffsetDateTime = datetime!(2026-11-25 10:00 UTC);
fn principal(status: AccountStatus) -> Principal {
    Principal {
        user_id: UserId(Uuid::from_u128(1)),
        session_id: SessionId(Uuid::from_u128(2)),
        terms_pending: false,
        account_status: status,
        is_staff: false,
    }
}

fn account_user() -> User {
    User {
        id: UserId(Uuid::from_u128(1)),
        email: Email::parse("ana@exemplo.com").unwrap(),
        display_name: None,
    }
}

fn users() -> Arc<MockUserRepository> {
    let mut users = MockUserRepository::new();
    users
        .expect_find_by_id()
        .returning(|_| Ok(Some(account_user())));
    Arc::new(users)
}

fn clock() -> Arc<MockClock> {
    let mut clock = MockClock::new();
    clock.expect_now().returning(|| NOW);
    Arc::new(clock)
}

fn ids() -> Arc<MockIdGenerator> {
    let mut ids = MockIdGenerator::new();
    ids.expect_uuid().returning(|| Uuid::from_u128(42));
    Arc::new(ids)
}

fn dispatch(
    notifications: MockNotificationRepository,
    mailer: MockAccountMailer,
) -> Arc<DispatchNotification> {
    Arc::new(DispatchNotification::new(
        Arc::new(notifications),
        Arc::new(mailer),
        clock(),
    ))
}

fn silent_dispatch() -> Arc<DispatchNotification> {
    let mut notifications = MockNotificationRepository::new();
    notifications.expect_insert().returning(|_| Ok(()));
    let mut mailer = MockAccountMailer::new();
    mailer.expect_send().returning(|_, _, _| Ok(()));
    dispatch(notifications, mailer)
}

fn profile(graduation_year: Option<i32>) -> MockProfileRepository {
    let mut profiles = MockProfileRepository::new();
    profiles.expect_find().returning(move |_| {
        Ok(Some(StoredProfile {
            profile: Profile {
                graduation_year: graduation_year.map(|y| AcademicYear::parse(y).unwrap()),
                ..Profile::default()
            },
            full_name_locked: false,
        }))
    });
    profiles
}

fn open_challenge() -> InstitutionalEmailChallenge {
    InstitutionalEmailChallenge::new(
        Uuid::from_u128(9),
        Uuid::from_u128(1),
        "ana@usp.br".into(),
        "h:inst:ana@usp.br:123456".into(),
        NOW + time::Duration::minutes(10),
    )
}

fn challenges_with(
    challenge: Option<InstitutionalEmailChallenge>,
) -> MockInstitutionalEmailChallengeRepository {
    let mut challenges = MockInstitutionalEmailChallengeRepository::new();
    challenges
        .expect_find_open()
        .returning(move |_, _| Ok(challenge.clone()));
    challenges
}

fn hasher() -> MockTokenHasher {
    let mut hasher = MockTokenHasher::new();
    hasher.expect_hash().returning(|value| format!("h:{value}"));
    hasher
        .expect_matches()
        .returning(|value, hash| format!("h:{value}") == hash);
    hasher
}

fn service(
    profiles: MockProfileRepository,
    challenges: MockInstitutionalEmailChallengeRepository,
    verifications: MockVerificationRepository,
    badges: MockBadgeRepository,
    dispatch: Arc<DispatchNotification>,
) -> ConfirmInstitutionalCode {
    let grant = GrantBadgesForVerification::new(Arc::new(badges), ids());
    ConfirmInstitutionalCode::new(
        Arc::new(profiles),
        Arc::new(challenges),
        Arc::new(verifications),
        Arc::new(grant),
        Arc::new(hasher()),
        ids(),
        users(),
        dispatch,
        clock(),
        AuthSettings::default(),
    )
}

#[tokio::test]
async fn ac_10_br_12_confirm_code_approves_and_grants_student_badge() {
    let mut challenges = challenges_with(Some(open_challenge()));
    challenges
        .expect_save()
        .withf(|challenge| challenge.used_at == Some(NOW))
        .times(1)
        .returning(|_| Ok(()));
    let mut verifications = MockVerificationRepository::new();
    verifications
        .expect_insert()
        .withf(|verification, evidence| {
            verification.status == VerificationStatus::Aprovado
                && verification.item_type == VerificationItemType::Matricula
                && verification.method == VerificationMethod::EmailInstitucional
                && verification.decided_by.is_none()
                && evidence.is_none()
        })
        .times(1)
        .returning(|_, _| Ok(()));
    let mut badges = MockBadgeRepository::new();
    badges
        .expect_insert()
        .withf(|badge| {
            badge.kind == domain::modules::badges::BadgeType::Estudante
                && badge.valid_until == Some(datetime!(2027-12-31 23:59:59 UTC))
                && badge.verification_id == Uuid::from_u128(42)
        })
        .times(1)
        .returning(|_| Ok(()));
    let mut notifications = MockNotificationRepository::new();
    notifications
        .expect_insert()
        .withf(|n| n.kind == NotificationKind::VerificationDecided)
        .times(1)
        .returning(|_| Ok(()));
    let mut mailer = MockAccountMailer::new();
    mailer
        .expect_send()
        .withf(|to, kind, _| {
            to.as_str() == "ana@exemplo.com" && *kind == NotificationKind::VerificationDecided
        })
        .times(1)
        .returning(|_, _, _| Ok(()));

    let result = service(
        profile(Some(2026)),
        challenges,
        verifications,
        badges,
        dispatch(notifications, mailer),
    )
    .execute(&principal(AccountStatus::Ativa), "ana@usp.br", "123456")
    .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn ac_12_br_12_institutional_email_is_not_used_as_login_or_mailing() {
    // O único e-mail enviado depois da confirmação vai para o endereço da conta,
    // nunca para o institucional (ver o `withf` do teste anterior); aqui garantimos
    // que nenhum envio acontece quando o código está errado.
    let mut challenges = challenges_with(Some(open_challenge()));
    challenges.expect_save().returning(|_| Ok(()));
    let mut mailer = MockAccountMailer::new();
    mailer.expect_send().never();

    let result = service(
        profile(Some(2026)),
        challenges,
        MockVerificationRepository::new(),
        MockBadgeRepository::new(),
        dispatch(MockNotificationRepository::new(), mailer),
    )
    .execute(&principal(AccountStatus::Ativa), "ana@usp.br", "000000")
    .await;

    assert!(matches!(
        result,
        Err(VerificationAppError::WrongCode { remaining: 4 })
    ));
}

#[tokio::test]
async fn ac_11_br_12_wrong_code_saves_the_attempt() {
    let mut challenges = challenges_with(Some(open_challenge()));
    challenges
        .expect_save()
        .withf(|challenge| challenge.attempts == 1)
        .times(1)
        .returning(|_| Ok(()));

    let result = service(
        profile(Some(2026)),
        challenges,
        MockVerificationRepository::new(),
        MockBadgeRepository::new(),
        silent_dispatch(),
    )
    .execute(&principal(AccountStatus::Ativa), "ana@usp.br", "111111")
    .await;

    assert!(matches!(
        result,
        Err(VerificationAppError::WrongCode { remaining: 4 })
    ));
}

#[tokio::test]
async fn ac_11_br_12_a_locked_challenge_refuses_even_the_right_code() {
    let mut locked = open_challenge();
    locked.attempts = 5;
    let mut challenges = challenges_with(Some(locked));
    challenges.expect_save().returning(|_| Ok(()));

    let result = service(
        profile(Some(2026)),
        challenges,
        MockVerificationRepository::new(),
        MockBadgeRepository::new(),
        silent_dispatch(),
    )
    .execute(&principal(AccountStatus::Ativa), "ana@usp.br", "123456")
    .await;

    assert!(matches!(result, Err(VerificationAppError::CodeLocked)));
}

#[tokio::test]
async fn br_12_without_an_open_challenge_the_code_is_expired() {
    let result = service(
        profile(Some(2026)),
        challenges_with(None),
        MockVerificationRepository::new(),
        MockBadgeRepository::new(),
        silent_dispatch(),
    )
    .execute(&principal(AccountStatus::Ativa), "ana@usp.br", "123456")
    .await;

    assert!(matches!(result, Err(VerificationAppError::CodeExpired)));
}

#[tokio::test]
async fn br_13_the_expected_graduation_year_is_required_and_the_code_is_kept() {
    let mut challenges = challenges_with(Some(open_challenge()));
    challenges.expect_save().never();

    let result = service(
        profile(None),
        challenges,
        MockVerificationRepository::new(),
        MockBadgeRepository::new(),
        silent_dispatch(),
    )
    .execute(&principal(AccountStatus::Ativa), "ana@usp.br", "123456")
    .await;

    assert!(matches!(
        result,
        Err(VerificationAppError::GraduationYearRequired)
    ));
}
