use super::*;
use crate::modules::auth::{MockUserRepository, Principal, User};
use crate::modules::notifications::{
    DispatchNotification, MockAccountMailer, MockNotificationRepository,
};
use crate::modules::privacy::{
    MockDisplayConsentRepository, MockPublicAuthorRepository, MockPublicDisplayTermsPolicy,
    PrivacyAppError,
};
use crate::shared::MockClock;
use domain::modules::auth::{AccountStatus, DocumentVersion, Email, SessionId, UserId};
use domain::modules::notifications::NotificationKind;
use domain::modules::privacy::DisplayMode;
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

fn terms() -> MockPublicDisplayTermsPolicy {
    let mut terms = MockPublicDisplayTermsPolicy::new();
    terms
        .expect_current()
        .returning(|| DocumentVersion::new("3").unwrap());
    terms
}

fn dispatch(notifications: MockNotificationRepository) -> Arc<DispatchNotification> {
    Arc::new(DispatchNotification::new(
        Arc::new(notifications),
        Arc::new(MockAccountMailer::new()),
        clock(),
    ))
}

fn users() -> Arc<MockUserRepository> {
    let mut users = MockUserRepository::new();
    users.expect_find_by_id().returning(|_| {
        Ok(Some(User {
            id: UserId(Uuid::from_u128(1)),
            email: Email::parse("ana@exemplo.com").unwrap(),
            display_name: None,
        }))
    });
    Arc::new(users)
}

fn service(
    authors: MockPublicAuthorRepository,
    consent: MockDisplayConsentRepository,
    notifications: MockNotificationRepository,
) -> SetDisplayMode {
    SetDisplayMode::new(
        Arc::new(authors),
        Arc::new(consent),
        Arc::new(terms()),
        users(),
        dispatch(notifications),
        clock(),
    )
}

fn version(raw: &str) -> Option<DocumentVersion> {
    Some(DocumentVersion::new(raw).unwrap())
}

#[tokio::test]
async fn ac_46_br_29_public_mode_requires_current_terms_acceptance() {
    for accepted in [None, version("2")] {
        let mut authors = MockPublicAuthorRepository::new();
        authors.expect_set_display_mode().never();
        let mut consent = MockDisplayConsentRepository::new();
        consent.expect_record().never();

        let result = service(authors, consent, MockNotificationRepository::new())
            .execute(
                &principal(AccountStatus::Ativa),
                DisplayMode::Publico,
                accepted,
                "1.2.3.4",
            )
            .await;

        assert!(matches!(result, Err(PrivacyAppError::ConsentRequired)));
    }
}

#[tokio::test]
async fn ac_46_br_29_public_mode_with_current_acceptance_is_saved_and_notified() {
    let mut consent = MockDisplayConsentRepository::new();
    consent
        .expect_record()
        .withf(|user, version, ip, at| {
            *user == UserId(Uuid::from_u128(1))
                && version.as_str() == "3"
                && ip == "1.2.3.4"
                && *at == NOW
        })
        .times(1)
        .returning(|_, _, _, _| Ok(()));
    let mut authors = MockPublicAuthorRepository::new();
    authors
        .expect_set_display_mode()
        .withf(|user, mode| *user == UserId(Uuid::from_u128(1)) && *mode == DisplayMode::Publico)
        .times(1)
        .returning(|_, _| Ok(()));
    let mut notifications = MockNotificationRepository::new();
    notifications
        .expect_insert()
        .withf(|n| {
            n.kind == NotificationKind::DisplayModeChanged
                && n.payload.get("mode") == Some("publico")
        })
        .times(1)
        .returning(|_| Ok(()));

    let result = service(authors, consent, notifications)
        .execute(
            &principal(AccountStatus::Ativa),
            DisplayMode::Publico,
            version("3"),
            "1.2.3.4",
        )
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn ac_45_br_29_hidden_mode_needs_no_acceptance() {
    let mut consent = MockDisplayConsentRepository::new();
    consent.expect_record().never();
    let mut authors = MockPublicAuthorRepository::new();
    authors
        .expect_set_display_mode()
        .withf(|_, mode| *mode == DisplayMode::Oculto)
        .times(1)
        .returning(|_, _| Ok(()));
    let mut notifications = MockNotificationRepository::new();
    notifications.expect_insert().times(1).returning(|_| Ok(()));

    let result = service(authors, consent, notifications)
        .execute(
            &principal(AccountStatus::Ativa),
            DisplayMode::Oculto,
            None,
            "1.2.3.4",
        )
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn br_35_set_display_mode_rejects_deactivated_account() {
    let result = service(
        MockPublicAuthorRepository::new(),
        MockDisplayConsentRepository::new(),
        MockNotificationRepository::new(),
    )
    .execute(
        &principal(AccountStatus::Desativada),
        DisplayMode::Oculto,
        None,
        "1.2.3.4",
    )
    .await;

    assert!(matches!(result, Err(PrivacyAppError::Access(_))));
}
