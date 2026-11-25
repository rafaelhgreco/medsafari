use crate::test_support::{COOKIE, Ports, authed, send, versions};

use axum::{
    Router,
    http::{Method, StatusCode},
};

use domain::modules::progress::AttemptId;

use serde_json::{Value, json};

use uuid::Uuid;

fn app(ports: Ports) -> Router {
    crate::auth_router(ports.api())
}

fn attempt_json(n: u128) -> Value {
    json!({
        "attempt_id": Uuid::from_u128(n).to_string(),
        "question_id": format!("q-{n}"),
        "selected_option": "C",
        "is_correct": true,
        "answered_at": "2026-11-15T12:34:56Z"
    })
}

fn accepted() -> Option<application::modules::auth::TermsVersions> {
    Some(versions("2", "2"))
}

#[tokio::test]
async fn ac_31_br_18_record_new_attempt_is_201() {
    let mut ports = authed(accepted());
    ports
        .attempts
        .expect_insert_one()
        .withf(|_, a, _| a.attempt_id == AttemptId(Uuid::from_u128(7)) && a.question_id == "q-7")
        .times(1)
        .returning(|_, _, _| Ok(true));

    let response = send(
        app(ports),
        Method::POST,
        "/api/progress/attempts",
        Some(COOKIE),
        Some(attempt_json(7)),
    )
    .await;

    assert_eq!(response.status(), StatusCode::CREATED);
}

#[tokio::test]
async fn ac_32_br_18_record_existing_attempt_is_200() {
    let mut ports = authed(accepted());
    ports
        .attempts
        .expect_insert_one()
        .returning(|_, _, _| Ok(false));

    let response = send(
        app(ports),
        Method::POST,
        "/api/progress/attempts",
        Some(COOKIE),
        Some(attempt_json(7)),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn ac_33_br_19_record_accepts_unknown_question_id() {
    let mut ports = authed(accepted());
    ports
        .attempts
        .expect_insert_one()
        .returning(|_, _, _| Ok(true));
    let mut body = attempt_json(8);
    body["question_id"] = json!("questao-que-nao-existe");

    let response = send(
        app(ports),
        Method::POST,
        "/api/progress/attempts",
        Some(COOKIE),
        Some(body),
    )
    .await;

    assert_eq!(response.status(), StatusCode::CREATED);
}

#[tokio::test]
async fn ac_26_br_14_record_with_terms_pending_is_403() {
    let ports = authed(Some(versions("1", "1")));

    let response = send(
        app(ports),
        Method::POST,
        "/api/progress/attempts",
        Some(COOKIE),
        Some(attempt_json(7)),
    )
    .await;

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}
