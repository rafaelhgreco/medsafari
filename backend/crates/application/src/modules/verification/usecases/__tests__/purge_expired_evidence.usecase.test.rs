use super::*;
use crate::modules::verification::{MockFileStorage, MockVerificationRepository};
use crate::shared::MockClock;
use std::sync::Arc;
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

const NOW: OffsetDateTime = datetime!(2026-11-25 10:00 UTC);
fn clock() -> Arc<MockClock> {
    let mut clock = MockClock::new();
    clock.expect_now().returning(|| NOW);
    Arc::new(clock)
}

#[tokio::test]
async fn ac_29_br_22_purge_deletes_file_and_keeps_record() {
    let mut verifications = MockVerificationRepository::new();
    verifications
        .expect_expired_evidence()
        .withf(|now| *now == NOW)
        .returning(|_| {
            Ok(vec![
                (Uuid::from_u128(5), "evidence-a".into()),
                (Uuid::from_u128(6), "evidence-b".into()),
            ])
        });
    verifications
        .expect_clear_file()
        .times(2)
        .returning(|_| Ok(()));
    let mut storage = MockFileStorage::new();
    storage.expect_delete().times(2).returning(|_| Ok(()));

    let purged = PurgeExpiredEvidence::new(Arc::new(verifications), Arc::new(storage), clock())
        .execute()
        .await
        .unwrap();

    assert_eq!(purged, 2);
}

#[tokio::test]
async fn ac_29_br_22_purge_with_nothing_expired_does_nothing() {
    let mut verifications = MockVerificationRepository::new();
    verifications
        .expect_expired_evidence()
        .returning(|_| Ok(vec![]));
    let mut storage = MockFileStorage::new();
    storage.expect_delete().never();

    let purged = PurgeExpiredEvidence::new(Arc::new(verifications), Arc::new(storage), clock())
        .execute()
        .await
        .unwrap();

    assert_eq!(purged, 0);
}
