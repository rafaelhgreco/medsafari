use super::*;
use crate::os_id_generator::OsIdGenerator;

use application::{Clock, IdGenerator};

#[test]
fn ac_21_br_11_system_clock_and_id_generator_produce_fresh_values() {
    let before = time::OffsetDateTime::now_utc();
    let now = SystemClock.now();
    let after = time::OffsetDateTime::now_utc();

    assert!(before <= now && now <= after);
    assert_ne!(OsIdGenerator.uuid(), OsIdGenerator.uuid());
}
