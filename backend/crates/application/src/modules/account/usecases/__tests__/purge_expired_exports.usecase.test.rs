use super::*;
use crate::modules::account::MockDataExportRepository;
use crate::modules::verification::MockFileStorage;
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
async fn ac_66_br_41_purge_deletes_expired_exports_and_their_files() {
    let mut exports = MockDataExportRepository::new();
    exports
        .expect_expired()
        .withf(|now| *now == NOW)
        .returning(|_| {
            Ok(vec![
                (Uuid::from_u128(1), "export-a".into()),
                (Uuid::from_u128(2), "export-b".into()),
            ])
        });
    exports.expect_delete().times(2).returning(|_| Ok(()));
    let mut storage = MockFileStorage::new();
    storage.expect_delete().times(2).returning(|_| Ok(()));

    let purged = PurgeExpiredExports::new(Arc::new(exports), Arc::new(storage), clock())
        .execute()
        .await
        .unwrap();

    assert_eq!(purged, 2);
}
