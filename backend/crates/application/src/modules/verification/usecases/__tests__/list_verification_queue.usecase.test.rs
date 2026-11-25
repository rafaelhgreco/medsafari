use crate::modules::auth::Principal;
use crate::modules::verification::{DecisionError, MockVerificationRepository};
use crate::shared::MockClock;
use domain::modules::auth::{AccountStatus, SessionId, UserId};
use domain::modules::verification::{Verification, VerificationItemType, VerificationMethod};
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

use crate::modules::verification::ListVerificationQueue;

fn service(entries: Vec<Verification>) -> ListVerificationQueue {
    let mut verifications = MockVerificationRepository::new();
    verifications
        .expect_queue()
        .withf(|limit, offset| *limit == 100 && *offset == 0)
        .returning(move |_, _| Ok(entries.clone()));
    ListVerificationQueue::new(Arc::new(verifications), clock())
}

fn at(item_id: u128, submitted_at: OffsetDateTime) -> Verification {
    Verification::submit(
        Uuid::from_u128(item_id),
        Uuid::from_u128(OWNER),
        VerificationItemType::Crm,
        Uuid::from_u128(item_id),
        VerificationMethod::CarteiraCrm,
        submitted_at,
        item_id == 3,
    )
}

#[tokio::test]
async fn ac_33_br_24_queue_is_ordered_by_arrival() {
    let queue = service(vec![
        at(1, datetime!(2026-11-24 10:00 UTC)),
        at(2, datetime!(2026-11-24 11:00 UTC)),
        at(3, datetime!(2026-11-24 12:00 UTC)),
    ]);

    let items = queue.execute(&principal(true)).await.unwrap();

    let ids: Vec<_> = items.iter().map(|item| item.id).collect();
    assert_eq!(
        ids,
        [Uuid::from_u128(1), Uuid::from_u128(2), Uuid::from_u128(3)]
    );
    assert_eq!(items[0].item_type, VerificationItemType::Crm);
    assert!(items[2].crm_conflict);
    assert!(!items[0].crm_conflict);
}

#[tokio::test]
async fn ac_38_br_26_queue_flags_overdue() {
    let queue = service(vec![
        at(1, datetime!(2026-11-02 10:00 UTC)),
        at(2, datetime!(2026-11-24 10:00 UTC)),
    ]);

    let items = queue.execute(&principal(true)).await.unwrap();

    assert!(items[0].overdue);
    assert!(!items[1].overdue);
}

#[tokio::test]
async fn ac_35_br_24_queue_rejects_non_staff() {
    let result = service(vec![]).execute(&principal(false)).await;

    assert!(matches!(result, Err(DecisionError::Access(_))));
}
