use super::*;
use crate::modules::auth::{SessionId, UserId};

#[test]
fn ac_15_br_01_ids_are_distinct_types_with_value_equality() {
    let raw = Uuid::from_u128(1);

    assert_eq!(UserId(raw), UserId(raw));
    assert_eq!(SessionId(raw).0, raw);
    assert_eq!(AttemptId(raw).0, raw);
}
