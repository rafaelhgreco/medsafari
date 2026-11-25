use super::*;
use crate::modules::auth::Principal;
use crate::modules::verification::{DecisionError, DomainRequest, MockEmailDomainRepository};
use domain::modules::auth::{AccountStatus, SessionId, UserId};
use std::sync::Arc;
use time::macros::datetime;
use uuid::Uuid;

fn principal(is_staff: bool) -> Principal {
    Principal {
        user_id: UserId(Uuid::from_u128(1)),
        session_id: SessionId(Uuid::from_u128(2)),
        terms_pending: false,
        account_status: AccountStatus::Ativa,
        is_staff,
    }
}

#[tokio::test]
async fn ac_13_br_43_staff_sees_the_requested_domains() {
    let mut domains = MockEmailDomainRepository::new();
    domains
        .expect_recent_requests()
        .withf(|limit| *limit == 100)
        .returning(|_| {
            Ok(vec![DomainRequest {
                domain: "nova.edu.br".into(),
                requests: 3,
                last_requested_at: datetime!(2026-11-25 10:00 UTC),
            }])
        });

    let found = ListDomainRequests::new(Arc::new(domains))
        .execute(&principal(true))
        .await
        .unwrap();

    assert_eq!(found[0].domain, "nova.edu.br");
    assert_eq!(found[0].requests, 3);
}

#[tokio::test]
async fn ac_35_br_24_domain_requests_reject_non_staff() {
    let mut domains = MockEmailDomainRepository::new();
    domains.expect_recent_requests().never();

    let result = ListDomainRequests::new(Arc::new(domains))
        .execute(&principal(false))
        .await;

    assert!(matches!(result, Err(DecisionError::Access(_))));
}
