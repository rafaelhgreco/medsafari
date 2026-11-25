use super::*;
use crate::AuthSettings;
use crate::modules::badges::{ExpiringBadge, MockBadgeRepository};
use crate::modules::notifications::{
    DispatchNotification, MockAccountMailer, MockNotificationRepository,
};
use crate::shared::MockClock;
use domain::modules::auth::{AccountStatus, Email, UserId};
use domain::modules::notifications::NotificationKind;
use std::sync::Arc;
use time::macros::datetime;
use uuid::Uuid;

const NOW: time::OffsetDateTime = datetime!(2027-12-01 10:00 UTC);

fn expiring(n: u128) -> ExpiringBadge {
    ExpiringBadge {
        badge_id: Uuid::from_u128(n),
        user_id: UserId(Uuid::from_u128(n)),
        email: Email::parse(&format!("u{n}@exemplo.com")).unwrap(),
        account: AccountStatus::Ativa,
        valid_until: datetime!(2027-12-31 23:59:59 UTC),
    }
}

fn dispatcher(inserts: usize, sends: usize) -> Arc<DispatchNotification> {
    let mut notifications = MockNotificationRepository::new();
    notifications
        .expect_insert()
        .withf(|n| {
            n.kind == NotificationKind::StudentBadgeExpiring
                && n.payload.get("valid_until") == Some("2027-12-31")
        })
        .times(inserts)
        .returning(|_| Ok(()));
    let mut mailer = MockAccountMailer::new();
    mailer
        .expect_send()
        .times(sends)
        .returning(|_, _, _| Ok(()));
    let mut clock = MockClock::new();
    clock.expect_now().returning(|| NOW);
    Arc::new(DispatchNotification::new(
        Arc::new(notifications),
        Arc::new(mailer),
        Arc::new(clock),
    ))
}

fn service(
    badges: MockBadgeRepository,
    dispatch: Arc<DispatchNotification>,
) -> WarnExpiringStudentBadges {
    let mut clock = MockClock::new();
    clock.expect_now().returning(|| NOW);
    WarnExpiringStudentBadges::new(
        Arc::new(badges),
        dispatch,
        Arc::new(clock),
        AuthSettings::default(),
    )
}

#[tokio::test]
async fn ac_42_br_13_warn_notifies_each_expiring_badge_and_marks_it() {
    let mut badges = MockBadgeRepository::new();
    badges
        .expect_expiring_students()
        .withf(|from, to| *from == NOW && *to == NOW + time::Duration::days(30))
        .returning(|_, _| Ok(vec![expiring(1), expiring(2)]));
    badges.expect_mark_warned().times(2).returning(|_| Ok(()));

    let warned = service(badges, dispatcher(2, 2)).execute().await.unwrap();

    assert_eq!(warned, 2);
}

#[tokio::test]
async fn ac_42_br_13_warn_runs_once_per_badge() {
    let mut badges = MockBadgeRepository::new();
    badges
        .expect_expiring_students()
        .returning(|_, _| Ok(vec![]));
    badges.expect_mark_warned().never();

    let warned = service(badges, dispatcher(0, 0)).execute().await.unwrap();

    assert_eq!(warned, 0);
}
