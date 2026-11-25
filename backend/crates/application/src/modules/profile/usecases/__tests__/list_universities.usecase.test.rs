use super::*;
use crate::modules::auth::Principal;
use crate::modules::profile::MockUniversityRepository;
use domain::modules::auth::{AccountStatus, SessionId, UserId};
use uuid::Uuid;

fn principal(status: AccountStatus) -> Principal {
    Principal {
        user_id: UserId(Uuid::from_u128(1)),
        session_id: SessionId(Uuid::from_u128(2)),
        terms_pending: false,
        account_status: status,
        is_staff: false,
    }
}
use crate::modules::profile::University;
use std::sync::Arc;

#[tokio::test]
async fn br_05_search_clamps_the_limit_to_50() {
    let mut universities = MockUniversityRepository::new();
    universities
        .expect_search()
        .withf(|query, limit| query.as_deref() == Some("usp") && *limit == 50)
        .returning(|_, _| {
            Ok(vec![University {
                id: Uuid::nil(),
                name: "USP".into(),
                uf: "SP".into(),
            }])
        });

    let found = ListUniversities::new(Arc::new(universities))
        .execute(&principal(AccountStatus::Ativa), Some("usp"), 5000)
        .await
        .unwrap();

    assert_eq!(found.len(), 1);
}

#[tokio::test]
async fn br_05_search_uses_at_least_one_result() {
    let mut universities = MockUniversityRepository::new();
    universities
        .expect_search()
        .withf(|_, limit| *limit == 1)
        .returning(|_, _| Ok(vec![]));

    let found = ListUniversities::new(Arc::new(universities))
        .execute(&principal(AccountStatus::Ativa), None, 0)
        .await
        .unwrap();

    assert!(found.is_empty());
}
