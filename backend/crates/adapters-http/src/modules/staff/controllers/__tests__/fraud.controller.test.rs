use crate::account_test_support::AccountPorts;
use crate::test_support::{COOKIE, send};

use axum::{
    Router,
    http::{Method, StatusCode},
};
use domain::modules::auth::AccountStatus;
use serde_json::json;

fn app(ports: AccountPorts) -> Router {
    crate::staff_router(ports.staff_api())
}

fn staff() -> AccountPorts {
    AccountPorts::new()
        .signed_in(AccountStatus::Ativa, true)
        .silent_notifications()
}

const FRAUD: &str = "/api/staff/users/00000000-0000-0000-0000-000000000001/fraud";

#[tokio::test]
async fn ac_44_br_28_fraud_returns_204() {
    let mut ports = staff();
    ports
        .badges
        .expect_revoke_all()
        .times(1)
        .returning(|_, _| Ok(2));
    ports
        .suspension
        .expect_suspend_and_revoke_sessions()
        .times(1)
        .returning(|_, _| Ok(()));

    let response = send(
        app(ports),
        Method::POST,
        FRAUD,
        Some(COOKIE),
        Some(json!({"note": "comprovante falso"})),
    )
    .await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn ac_44_br_28_fraud_without_a_note_is_422() {
    let response = send(
        app(staff()),
        Method::POST,
        FRAUD,
        Some(COOKIE),
        Some(json!({"note": " "})),
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn ac_35_br_24_fraud_is_403_for_regular_users() {
    let ports = AccountPorts::new().signed_in(AccountStatus::Ativa, false);

    let response = send(
        app(ports),
        Method::POST,
        FRAUD,
        Some(COOKIE),
        Some(json!({"note": "x"})),
    )
    .await;

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}
