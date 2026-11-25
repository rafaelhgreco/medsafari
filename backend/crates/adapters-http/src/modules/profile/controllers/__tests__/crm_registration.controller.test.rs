use crate::account_test_support::AccountPorts;
use crate::test_support::{COOKIE, body_of, send};

use axum::{
    Router,
    http::{Method, StatusCode, header},
};
use domain::modules::auth::AccountStatus;
use serde_json::json;

fn app(ports: AccountPorts) -> Router {
    crate::account_router(ports.account_api())
}

fn signed_in() -> AccountPorts {
    AccountPorts::new().signed_in(AccountStatus::Ativa, false)
}

fn problem_json(response: &axum::http::Response<axum::body::Body>) -> bool {
    response
        .headers()
        .get(header::CONTENT_TYPE)
        .is_some_and(|v| v == "application/problem+json")
}

#[tokio::test]
async fn ac_09_br_06_post_crm_returns_201_with_the_normalized_entry() {
    let mut ports = signed_in();
    ports.crms.expect_insert().times(1).returning(|_, _| Ok(()));

    let response = send(
        app(ports),
        Method::POST,
        "/api/profile/crm-registrations",
        Some(COOKIE),
        Some(json!({"number": "222", "uf": "rj"})),
    )
    .await;

    assert_eq!(response.status(), StatusCode::CREATED);
    let body = body_of(response).await;
    assert_eq!(body["number"], "222");
    assert_eq!(body["uf"], "RJ");
    assert_eq!(body["id"], "00000000-0000-0000-0000-00000000002a");
}

#[tokio::test]
async fn br_06_post_duplicate_crm_is_409() {
    let mut ports = signed_in();
    ports
        .crms
        .expect_insert()
        .returning(|_, _| Err(application::shared::PortError::Conflict("crm".into())));

    let response = send(
        app(ports),
        Method::POST,
        "/api/profile/crm-registrations",
        Some(COOKIE),
        Some(json!({"number": "111", "uf": "SP"})),
    )
    .await;

    assert_eq!(response.status(), StatusCode::CONFLICT);
    assert!(problem_json(&response));
}

#[tokio::test]
async fn ac_09_br_06_post_crm_with_invalid_number_or_uf_is_422() {
    for body in [
        json!({"number": "12.3", "uf": "SP"}),
        json!({"number": "123", "uf": "XX"}),
    ] {
        let response = send(
            app(signed_in()),
            Method::POST,
            "/api/profile/crm-registrations",
            Some(COOKIE),
            Some(body),
        )
        .await;

        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }
}

#[tokio::test]
async fn br_06_delete_crm_returns_204_and_404_for_unknown() {
    let mut ports = signed_in();
    ports.crms.expect_delete().times(2).returning({
        let mut first = true;
        move |_, _| {
            let removed = first;
            first = false;
            Ok(removed)
        }
    });
    let uri = "/api/profile/crm-registrations/00000000-0000-0000-0000-000000000009";
    let app = app(ports);

    let removed = send(app.clone(), Method::DELETE, uri, Some(COOKIE), None).await;
    let missing = send(app, Method::DELETE, uri, Some(COOKIE), None).await;

    assert_eq!(removed.status(), StatusCode::NO_CONTENT);
    assert_eq!(missing.status(), StatusCode::NOT_FOUND);
}
