use super::*;
use crate::modules::badges::MockBadgeRepository;
use crate::shared::MockClock;
use std::sync::Arc;
use time::macros::datetime;

const NOW: time::OffsetDateTime = datetime!(2028-01-02 00:00 UTC);

#[tokio::test]
async fn ac_41_br_13_expire_revokes_past_valid_until() {
    let mut badges = MockBadgeRepository::new();
    badges
        .expect_revoke_expired()
        .withf(|now| *now == NOW)
        .times(1)
        .returning(|_| Ok(3));
    let mut clock = MockClock::new();
    clock.expect_now().returning(|| NOW);

    let revoked = ExpireStudentBadges::new(Arc::new(badges), Arc::new(clock))
        .execute()
        .await
        .unwrap();

    assert_eq!(revoked, 3);
}
