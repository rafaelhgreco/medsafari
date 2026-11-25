use crate::account_test_support::AccountPorts;
use crate::test_support::{COOKIE, body_of, send};

use axum::{
    Router,
    http::{Method, StatusCode},
};
use domain::modules::auth::AccountStatus;
use time::macros::datetime;

fn app(ports: AccountPorts) -> Router {
    crate::staff_router(ports.staff_api())
}

fn staff() -> AccountPorts {
    AccountPorts::new()
        .signed_in(AccountStatus::Ativa, true)
        .silent_notifications()
}

use application::modules::verification::DomainRequest;

#[tokio::test]
async fn ac_13_br_43_staff_lists_the_domain_requests() {
    let mut ports = staff();
    ports.domains.expect_recent_requests().returning(|_| {
        Ok(vec![DomainRequest {
            domain: "nova.edu.br".into(),
            requests: 3,
            last_requested_at: datetime!(2026-11-25 10:00 UTC),
        }])
    });

    let response = send(
        app(ports),
        Method::GET,
        "/api/staff/domain-requests",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    let body = body_of(response).await;
    assert_eq!(body[0]["domain"], "nova.edu.br");
    assert_eq!(body[0]["requests"], 3);
    assert_eq!(body[0]["last_requested_at"], "2026-11-25T10:00:00Z");
}

#[tokio::test]
async fn ac_35_br_24_domain_requests_are_403_for_regular_users() {
    let ports = AccountPorts::new().signed_in(AccountStatus::Ativa, false);

    let response = send(
        app(ports),
        Method::GET,
        "/api/staff/domain-requests",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}
