use super::*;
use crate::modules::auth::{MockUserRepository, Principal, User};
use crate::modules::badges::MockBadgeRepository;
use crate::modules::notifications::{
    DispatchNotification, MockAccountMailer, MockNotificationRepository,
};
use crate::modules::verification::{
    DecisionError, DecisionNotifier, MockVerificationRepository, StoredVerification,
};
use crate::shared::MockClock;
use domain::modules::auth::{AccountStatus, Email, SessionId, UserId};
use domain::modules::notifications::NotificationKind;
use domain::modules::verification::{
    Verification, VerificationItemType, VerificationMethod, VerificationStatus,
};
use std::sync::Arc;
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

const NOW: OffsetDateTime = datetime!(2026-11-25 10:00 UTC);
const OWNER: u128 = 1;
const STAFF: u128 = 100;

fn principal(is_staff: bool) -> Principal {
    Principal {
        user_id: UserId(Uuid::from_u128(if is_staff { STAFF } else { OWNER })),
        session_id: SessionId(Uuid::from_u128(2)),
        terms_pending: false,
        account_status: AccountStatus::Ativa,
        is_staff,
    }
}

fn clock() -> Arc<MockClock> {
    let mut clock = MockClock::new();
    clock.expect_now().returning(|| NOW);
    Arc::new(clock)
}

fn users() -> Arc<MockUserRepository> {
    let mut users = MockUserRepository::new();
    users.expect_find_by_id().returning(|_| {
        Ok(Some(User {
            id: UserId(Uuid::from_u128(OWNER)),
            email: Email::parse("ana@exemplo.com").unwrap(),
            display_name: None,
        }))
    });
    users
        .expect_find_account_status()
        .returning(|_| Ok(Some(AccountStatus::Ativa)));
    Arc::new(users)
}

fn notifier(
    notifications: MockNotificationRepository,
    mailer: MockAccountMailer,
) -> Arc<DecisionNotifier> {
    let dispatch = DispatchNotification::new(Arc::new(notifications), Arc::new(mailer), clock());
    Arc::new(DecisionNotifier::new(users(), Arc::new(dispatch)))
}

fn silent_notifier() -> Arc<DecisionNotifier> {
    let mut notifications = MockNotificationRepository::new();
    notifications.expect_insert().returning(|_| Ok(()));
    let mut mailer = MockAccountMailer::new();
    mailer.expect_send().returning(|_, _, _| Ok(()));
    notifier(notifications, mailer)
}

fn pending(item_type: VerificationItemType, item_id: u128) -> Verification {
    Verification::submit(
        Uuid::from_u128(5),
        Uuid::from_u128(OWNER),
        item_type,
        Uuid::from_u128(item_id),
        VerificationMethod::Comprovante,
        datetime!(2026-11-20 10:00 UTC),
        false,
    )
}

fn stored(verification: Verification) -> StoredVerification {
    StoredVerification {
        verification,
        file_key: Some("evidence-5".into()),
        issued_at: None,
        evidence_delete_at: None,
    }
}

fn approved() -> StoredVerification {
    stored(
        pending(VerificationItemType::Crm, 10)
            .approve(Uuid::nil(), NOW)
            .unwrap(),
    )
}

fn service(
    verifications: MockVerificationRepository,
    badges: MockBadgeRepository,
    notifier: Arc<DecisionNotifier>,
) -> RevokeVerification {
    RevokeVerification::new(Arc::new(verifications), Arc::new(badges), notifier, clock())
}

fn finding(stored: StoredVerification) -> MockVerificationRepository {
    let mut verifications = MockVerificationRepository::new();
    verifications
        .expect_find()
        .returning(move |_| Ok(Some(stored.clone())));
    verifications
}

#[tokio::test]
async fn ac_43_br_27_revoke_notifies_with_reason() {
    let mut verifications = finding(approved());
    verifications
        .expect_save_decision()
        .withf(|v, delete_at| {
            v.status == VerificationStatus::Revogado
                && v.reason.as_deref() == Some("situação cancelada")
                && v.observed_status.as_ref().map(|s| s.as_text()) == Some("cancelada")
                && delete_at.is_none()
        })
        .times(1)
        .returning(|_, _| Ok(()));
    let mut badges = MockBadgeRepository::new();
    badges
        .expect_revoke_for_verification()
        .withf(|id, at| *id == Uuid::from_u128(5) && *at == NOW)
        .times(1)
        .returning(|_, _| Ok(2));
    let mut notifications = MockNotificationRepository::new();
    notifications
        .expect_insert()
        .withf(|n| {
            n.kind == NotificationKind::BadgeRevoked
                && n.payload.get("reason") == Some("situação cancelada")
        })
        .times(1)
        .returning(|_| Ok(()));
    let mut mailer = MockAccountMailer::new();
    mailer.expect_send().times(1).returning(|_, _, _| Ok(()));

    let result = service(verifications, badges, notifier(notifications, mailer))
        .execute(
            &principal(true),
            Uuid::from_u128(5),
            "situação cancelada",
            Some("cancelada"),
        )
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn ac_43_br_27_revoke_without_reason_is_refused() {
    let mut verifications = finding(approved());
    verifications.expect_save_decision().never();
    let mut badges = MockBadgeRepository::new();
    badges.expect_revoke_for_verification().never();

    let result = service(verifications, badges, silent_notifier())
        .execute(&principal(true), Uuid::from_u128(5), "  ", None)
        .await;

    assert!(matches!(result, Err(DecisionError::Invalid(_))));
}

#[tokio::test]
async fn br_27_only_an_approved_verification_can_be_revoked() {
    let mut verifications = finding(stored(pending(VerificationItemType::Crm, 10)));
    verifications.expect_save_decision().never();

    let result = service(verifications, MockBadgeRepository::new(), silent_notifier())
        .execute(&principal(true), Uuid::from_u128(5), "motivo", None)
        .await;

    assert!(matches!(result, Err(DecisionError::AlreadyDecided)));
}

#[tokio::test]
async fn ac_35_br_24_revoke_rejects_non_staff() {
    let result = service(
        MockVerificationRepository::new(),
        MockBadgeRepository::new(),
        silent_notifier(),
    )
    .execute(&principal(false), Uuid::from_u128(5), "motivo", None)
    .await;

    assert!(matches!(result, Err(DecisionError::Access(_))));
}
