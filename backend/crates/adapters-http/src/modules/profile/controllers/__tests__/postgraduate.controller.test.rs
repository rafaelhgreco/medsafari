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
async fn ac_26_br_21_post_postgraduate_returns_201() {
    let mut ports = signed_in();
    ports
        .postgraduates
        .expect_insert()
        .times(1)
        .returning(|_, _| Ok(()));

    let response = send(
        app(ports),
        Method::POST,
        "/api/profile/postgraduates",
        Some(COOKIE),
        Some(json!({
            "kind": "mestrado",
            "area": "Cardiologia",
            "institution": "USP",
            "year": 2022,
            "status": "concluida"
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::CREATED);
    assert_eq!(body_of(response).await["kind"], "mestrado");
}

#[tokio::test]
async fn ac_27_br_21_post_postgraduate_with_unknown_kind_is_422() {
    let response = send(
        app(signed_in()),
        Method::POST,
        "/api/profile/postgraduates",
        Some(COOKIE),
        Some(json!({"kind": "pos-doc", "area": "X", "institution": "Y", "status": "concluida"})),
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn br_06_delete_postgraduate_returns_204() {
    let mut ports = signed_in();
    ports
        .postgraduates
        .expect_delete()
        .returning(|_, _| Ok(true));

    let response = send(
        app(ports),
        Method::DELETE,
        "/api/profile/postgraduates/00000000-0000-0000-0000-000000000009",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}
