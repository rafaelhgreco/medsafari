use super::*;
use crate::AuthSettings;
use crate::modules::auth::{MockIdGenerator, MockSecretGenerator, MockTokenHasher, Principal};
use crate::modules::notifications::{
    DispatchNotification, MockAccountMailer, MockNotificationRepository,
};
use crate::modules::profile::{MockProfileRepository, StoredProfile};
use crate::modules::verification::{
    MockEmailDomainRepository, MockInstitutionalEmailChallengeRepository, VerificationAppError,
};
use crate::shared::MockClock;
use domain::modules::auth::{AccessCode, AccountStatus, SessionId, UserId};
use domain::modules::notifications::NotificationKind;
use domain::modules::profile::{Profile, UniversityRef};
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

const UNIVERSITY: u128 = 7;

fn profile_of(university: Option<UniversityRef>) -> MockProfileRepository {
    let mut profiles = MockProfileRepository::new();
    profiles.expect_find().returning(move |_| {
        Ok(Some(StoredProfile {
            profile: Profile {
                university: university.clone(),
                ..Profile::default()
            },
            full_name_locked: false,
        }))
    });
    profiles
}

fn service(
    profiles: MockProfileRepository,
    domains: MockEmailDomainRepository,
    challenges: MockInstitutionalEmailChallengeRepository,
    dispatch: Arc<DispatchNotification>,
) -> RequestInstitutionalCode {
    let mut secrets = MockSecretGenerator::new();
    secrets
        .expect_code()
        .returning(|| AccessCode::parse("123456").unwrap());
    let mut hasher = MockTokenHasher::new();
    hasher.expect_hash().returning(|value| format!("h:{value}"));
    RequestInstitutionalCode::new(
        Arc::new(profiles),
        Arc::new(domains),
        Arc::new(challenges),
        Arc::new(secrets),
        Arc::new(hasher),
        ids(),
        dispatch,
        clock(),
        AuthSettings::default(),
    )
}

fn listed_university() -> Option<UniversityRef> {
    Some(UniversityRef::Listed(Uuid::from_u128(UNIVERSITY)))
}

#[tokio::test]
async fn ac_10_br_12_request_stores_the_challenge_and_mails_the_institutional_address() {
    let mut domains = MockEmailDomainRepository::new();
    domains
        .expect_university_for_domain()
        .withf(|domain| domain == "usp.br")
        .returning(|_| Ok(Some(Uuid::from_u128(UNIVERSITY))));
    let mut challenges = MockInstitutionalEmailChallengeRepository::new();
    challenges
        .expect_replace()
        .withf(|challenge| {
            challenge.email == "ana@usp.br"
                && challenge.code_hash.starts_with("h:")
                && challenge.code_hash != "123456"
                && challenge.expires_at == NOW + time::Duration::minutes(15)
        })
        .times(1)
        .returning(|_| Ok(()));
    let mut mailer = MockAccountMailer::new();
    mailer
        .expect_send()
        .withf(|to, kind, payload| {
            to.as_str() == "ana@usp.br"
                && *kind == NotificationKind::InstitutionalCode
                && payload.get("code") == Some("123456")
                && payload.get("valid_minutes") == Some("15")
        })
        .times(1)
        .returning(|_, _, _| Ok(()));

    let result = service(
        profile_of(listed_university()),
        domains,
        challenges,
        dispatch(MockNotificationRepository::new(), mailer),
    )
    .execute(&principal(AccountStatus::Ativa), "Ana@USP.br")
    .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn ac_11_br_12_wrong_university_domain_is_rejected() {
    let mut domains = MockEmailDomainRepository::new();
    domains
        .expect_university_for_domain()
        .returning(|_| Ok(Some(Uuid::from_u128(99))));

    let result = service(
        profile_of(listed_university()),
        domains,
        MockInstitutionalEmailChallengeRepository::new(),
        silent_dispatch(),
    )
    .execute(&principal(AccountStatus::Ativa), "ana@outra.edu.br")
    .await;

    assert!(matches!(result, Err(VerificationAppError::WrongUniversity)));
}

#[tokio::test]
async fn ac_13_br_43_unlisted_domain_records_request_and_offers_proof() {
    let mut domains = MockEmailDomainRepository::new();
    domains
        .expect_university_for_domain()
        .returning(|_| Ok(None));
    domains
        .expect_record_request()
        .withf(|user, domain, at| {
            *user == UserId(Uuid::from_u128(1)) && domain == "nova.edu.br" && *at == NOW
        })
        .times(1)
        .returning(|_, _, _| Ok(()));

    let result = service(
        profile_of(listed_university()),
        domains,
        MockInstitutionalEmailChallengeRepository::new(),
        silent_dispatch(),
    )
    .execute(&principal(AccountStatus::Ativa), "ana@nova.edu.br")
    .await;

    assert!(matches!(result, Err(VerificationAppError::DomainNotListed)));
}

#[tokio::test]
async fn br_12_a_profile_without_a_listed_university_cannot_use_the_email_flow() {
    let result = service(
        profile_of(None),
        MockEmailDomainRepository::new(),
        MockInstitutionalEmailChallengeRepository::new(),
        silent_dispatch(),
    )
    .execute(&principal(AccountStatus::Ativa), "ana@usp.br")
    .await;

    assert!(matches!(result, Err(VerificationAppError::NoUniversity)));
}

#[tokio::test]
async fn br_12_invalid_email_is_refused() {
    let result = service(
        profile_of(listed_university()),
        MockEmailDomainRepository::new(),
        MockInstitutionalEmailChallengeRepository::new(),
        silent_dispatch(),
    )
    .execute(&principal(AccountStatus::Ativa), "isso-nao-e-email")
    .await;

    assert!(matches!(result, Err(VerificationAppError::InvalidEmail)));
}

#[tokio::test]
async fn br_35_request_rejects_deactivated_account() {
    let result = service(
        profile_of(listed_university()),
        MockEmailDomainRepository::new(),
        MockInstitutionalEmailChallengeRepository::new(),
        silent_dispatch(),
    )
    .execute(&principal(AccountStatus::Desativada), "ana@usp.br")
    .await;

    assert!(matches!(result, Err(VerificationAppError::Access(_))));
}
