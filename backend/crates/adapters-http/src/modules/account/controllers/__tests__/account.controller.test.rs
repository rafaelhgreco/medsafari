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
    AccountPorts::new()
        .signed_in(AccountStatus::Ativa, false)
        .silent_notifications()
}

#[tokio::test]
async fn ac_53_br_35_deactivate_returns_204() {
    let mut ports = signed_in();
    ports
        .accounts
        .expect_set_status()
        .withf(|_, status, due, revoke| {
            *status == AccountStatus::Desativada && due.is_none() && revoke.is_some()
        })
        .times(1)
        .returning(|_, _, _, _| Ok(()));

    let response = send(
        app(ports),
        Method::POST,
        "/api/account/deactivate",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn br_35_deactivating_an_already_deactivated_account_is_403() {
    let ports = AccountPorts::new().signed_in(AccountStatus::Desativada, false);

    let response = send(
        app(ports),
        Method::POST,
        "/api/account/deactivate",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn ac_55_br_36_reactivate_is_allowed_for_a_deactivated_principal() {
    let mut ports = AccountPorts::new().signed_in(AccountStatus::Desativada, false);
    ports
        .accounts
        .expect_set_status()
        .withf(|_, status, due, revoke| {
            *status == AccountStatus::Ativa && due.is_none() && revoke.is_none()
        })
        .times(1)
        .returning(|_, _, _, _| Ok(()));

    let response = send(
        app(ports),
        Method::POST,
        "/api/account/reactivate",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn br_36_reactivating_an_active_account_is_409() {
    let response = send(
        app(signed_in()),
        Method::POST,
        "/api/account/reactivate",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::CONFLICT);
    assert_eq!(body_of(response).await["title"], "Invalid Account State");
}

#[tokio::test]
async fn ac_56_br_37_wrong_email_is_422() {
    let mut ports = signed_in();
    ports.accounts.expect_set_status().never();

    let response = send(
        app(ports),
        Method::POST,
        "/api/account/deletion",
        Some(COOKIE),
        Some(json!({"email_confirmation": "outra@exemplo.com"})),
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body_of(response).await["title"], "Email Mismatch");
}

#[tokio::test]
async fn ac_57_br_37_deletion_returns_202_with_the_due_date() {
    let mut ports = signed_in();
    ports
        .accounts
        .expect_set_status()
        .withf(|_, status, due, revoke| {
            *status == AccountStatus::ExclusaoAgendada && due.is_some() && revoke.is_some()
        })
        .times(1)
        .returning(|_, _, _, _| Ok(()));

    let response = send(
        app(ports),
        Method::POST,
        "/api/account/deletion",
        Some(COOKIE),
        Some(json!({"email_confirmation": "ana@exemplo.com"})),
    )
    .await;

    assert_eq!(response.status(), StatusCode::ACCEPTED);
    assert_eq!(
        body_of(response).await["deletion_due_at"],
        "2026-12-18T12:00:00Z"
    );
}

#[tokio::test]
async fn ac_62_br_40_deletion_options_lists_three_destinations() {
    let response = send(
        app(signed_in()),
        Method::GET,
        "/api/account/deletion-options",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        body_of(response).await,
        json!({"export": true, "deactivate": true, "my_questions": true})
    );
}

#[tokio::test]
async fn ac_57_br_37_account_routes_without_a_session_are_401() {
    let response = send(
        app(AccountPorts::new()),
        Method::POST,
        "/api/account/deletion",
        None,
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
