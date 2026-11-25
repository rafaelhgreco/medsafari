use crate::account_test_support::AccountPorts;
use crate::test_support::{COOKIE, body_of, send};

use axum::{
    Router,
    http::{Method, StatusCode},
};
use domain::modules::auth::AccountStatus;
use serde_json::json;

fn app(ports: AccountPorts) -> Router {
    crate::account_router(ports.account_api())
}

fn signed_in() -> AccountPorts {
    AccountPorts::new().signed_in(AccountStatus::Ativa, false)
}

#[tokio::test]
async fn br_06_post_residency_returns_201() {
    let mut ports = signed_in();
    ports.specialties.expect_exists().returning(|_| Ok(true));
    ports
        .residencies
        .expect_insert()
        .times(1)
        .returning(|_, _| Ok(()));

    let response = send(
        app(ports),
        Method::POST,
        "/api/profile/residencies",
        Some(COOKIE),
        Some(json!({
            "specialty_id": "00000000-0000-0000-0000-000000000005",
            "institution": "Hospital X",
            "start_year": 2024,
            "end_year": 2027,
            "status": "em_curso"
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::CREATED);
    assert_eq!(body_of(response).await["status"], "em_curso");
}

#[tokio::test]
async fn br_06_post_residency_with_unknown_specialty_is_422() {
    let mut ports = signed_in();
    ports.specialties.expect_exists().returning(|_| Ok(false));

    let response = send(
        app(ports),
        Method::POST,
        "/api/profile/residencies",
        Some(COOKIE),
        Some(json!({
            "specialty_id": "00000000-0000-0000-0000-000000000005",
            "institution": "Hospital X",
            "start_year": 2024,
            "status": "em_curso"
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn br_06_delete_unknown_residency_is_404() {
    let mut ports = signed_in();
    ports
        .residencies
        .expect_delete()
        .returning(|_, _| Ok(false));

    let response = send(
        app(ports),
        Method::DELETE,
        "/api/profile/residencies/00000000-0000-0000-0000-000000000009",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
