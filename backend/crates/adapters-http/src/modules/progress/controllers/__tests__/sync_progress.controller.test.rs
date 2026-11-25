use crate::test_support::{COOKIE, Ports, authed, body_of, send, versions};

use axum::{
    Router,
    http::{Method, StatusCode},
};

use domain::modules::progress::{Attempt, AttemptId};

use serde_json::{Value, json};

use time::macros::datetime;

use uuid::Uuid;

const DEVICE: &str = "8f1d2c3e-0000-4000-8000-000000000001";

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

fn attempt(n: u128) -> Attempt {
    Attempt {
        attempt_id: AttemptId(Uuid::from_u128(n)),
        question_id: format!("q-{n}"),
        selected_option: "C".to_string(),
        is_correct: true,
        answered_at: datetime!(2026-11-15 12:34:56 UTC),
        device_id: None,
    }
}

fn sync_body(attempts: Vec<Value>) -> Value {
    json!({"schema_version": 1, "device_id": DEVICE, "attempts": attempts})
}

async fn sync(ports: Ports, body: Value) -> axum::http::Response<axum::body::Body> {
    send(
        app(ports),
        Method::POST,
        "/api/progress/sync",
        Some(COOKIE),
        Some(body),
    )
    .await
}

fn accepted() -> Option<application::modules::auth::TermsVersions> {
    Some(versions("2", "2"))
}

#[tokio::test]
async fn ac_28_br_16_sync_returns_full_progress() {
    let mut ports = authed(accepted());
    ports
        .attempts
        .expect_insert_many()
        .withf(|_, attempts, _| {
            attempts.len() == 2
                && attempts
                    .iter()
                    .all(|a| a.device_id == Some(Uuid::parse_str(DEVICE).unwrap()))
        })
        .times(1)
        .returning(|_, _, _| Ok(2));
    ports
        .attempts
        .expect_list()
        .returning(|_| Ok(vec![attempt(1), attempt(2), attempt(3)]));

    let response = sync(ports, sync_body(vec![attempt_json(1), attempt_json(2)])).await;

    assert_eq!(response.status(), StatusCode::OK);
    let body = body_of(response).await;
    assert_eq!(body["schema_version"], 1);
    assert_eq!(body["attempts"].as_array().unwrap().len(), 3);
    assert_eq!(body["attempts"][0], attempt_json(1));
}

#[tokio::test]
async fn ac_29_br_16_sync_repeated_returns_same_total() {
    let mut ports = authed(accepted());
    ports
        .attempts
        .expect_insert_many()
        .returning(|_, _, _| Ok(0));
    ports
        .attempts
        .expect_list()
        .returning(|_| Ok((1..=35).map(attempt).collect()));

    let response = sync(ports, sync_body(vec![attempt_json(31), attempt_json(32)])).await;

    assert_eq!(
        body_of(response).await["attempts"]
            .as_array()
            .unwrap()
            .len(),
        35
    );
}

#[tokio::test]
async fn ac_30_br_17_sync_with_empty_list_returns_account_attempts() {
    let mut ports = authed(accepted());
    ports
        .attempts
        .expect_insert_many()
        .returning(|_, _, _| Ok(0));
    ports
        .attempts
        .expect_list()
        .returning(|_| Ok((1..=30).map(attempt).collect()));

    let response = sync(ports, sync_body(vec![])).await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        body_of(response).await["attempts"]
            .as_array()
            .unwrap()
            .len(),
        30
    );
}

#[tokio::test]
async fn ac_28_br_16_sync_over_1000_attempts_is_422() {
    let attempts: Vec<Value> = (1..=1001).map(attempt_json).collect();

    let response = sync(authed(accepted()), sync_body(attempts)).await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body_of(response).await["title"], "Batch Too Large");
}

#[tokio::test]
async fn ac_26_br_14_sync_with_terms_pending_is_403() {
    let ports = authed(Some(versions("1", "1")));

    let response = sync(ports, sync_body(vec![attempt_json(1)])).await;

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(body_of(response).await["title"], "Terms Pending");
}

#[tokio::test]
async fn ac_28_br_16_unknown_schema_version_is_422() {
    let body = json!({"schema_version": 2, "device_id": DEVICE, "attempts": []});

    let response = sync(authed(accepted()), body).await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        body_of(response).await["title"],
        "Unsupported Schema Version"
    );
}

#[tokio::test]
async fn ac_28_br_16_sync_without_session_is_401() {
    let response = send(
        app(Ports::new()),
        Method::POST,
        "/api/progress/sync",
        None,
        Some(sync_body(vec![])),
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn ac_28_br_16_attempt_with_bad_timestamp_or_blank_fields_is_422() {
    let mut bad_time = attempt_json(1);
    bad_time["answered_at"] = json!("ontem de manha");
    let mut blank_question = attempt_json(2);
    blank_question["question_id"] = json!("  ");
    let mut blank_option = attempt_json(3);
    blank_option["selected_option"] = json!("");

    for bad in [bad_time, blank_question, blank_option] {
        let response = sync(authed(accepted()), sync_body(vec![bad])).await;

        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }
}
