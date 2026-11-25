use crate::account_test_support::AccountPorts;
use crate::test_support::{COOKIE, body_of, send};

use axum::{
    Router,
    http::{Method, StatusCode},
};
use domain::modules::auth::AccountStatus;
use serde_json::json;
use uuid::Uuid;

fn app(ports: AccountPorts) -> Router {
    crate::account_router(ports.account_api())
}

fn signed_in() -> AccountPorts {
    AccountPorts::new().signed_in(AccountStatus::Ativa, false)
}

use application::modules::profile::{Specialty, University};

#[tokio::test]
async fn br_05_universities_are_listed_with_the_query_and_a_clamped_limit() {
    let mut ports = signed_in();
    ports
        .universities
        .expect_search()
        .withf(|query, limit| query.as_deref() == Some("usp") && *limit == 50)
        .returning(|_, _| {
            Ok(vec![University {
                id: Uuid::from_u128(7),
                name: "USP".into(),
                uf: "SP".into(),
            }])
        });

    let response = send(
        app(ports),
        Method::GET,
        "/api/reference/universities?q=usp&limit=999",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    let body = body_of(response).await;
    assert_eq!(body[0]["name"], "USP");
    assert_eq!(body[0]["uf"], "SP");
}

#[tokio::test]
async fn br_05_universities_default_to_ten_results_without_a_query() {
    let mut ports = signed_in();
    ports
        .universities
        .expect_search()
        .withf(|query, limit| query.is_none() && *limit == 10)
        .returning(|_, _| Ok(vec![]));

    let response = send(
        app(ports),
        Method::GET,
        "/api/reference/universities",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_of(response).await, json!([]));
}

#[tokio::test]
async fn br_06_specialties_are_listed() {
    let mut ports = signed_in();
    ports.specialties.expect_list().returning(|| {
        Ok(vec![Specialty {
            id: Uuid::from_u128(5),
            name: "Cardiologia".into(),
        }])
    });

    let response = send(
        app(ports),
        Method::GET,
        "/api/reference/specialties",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_of(response).await[0]["name"], "Cardiologia");
}
