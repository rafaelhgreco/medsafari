use crate::account_test_support::AccountPorts;
use crate::test_support::{COOKIE, body_of};

use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use domain::modules::auth::AccountStatus;
use serde_json::json;
use tower::ServiceExt;
use uuid::Uuid;

fn app(ports: AccountPorts) -> Router {
    crate::account_router(ports.account_api())
}

fn signed_in() -> AccountPorts {
    AccountPorts::new()
        .signed_in(AccountStatus::Ativa, false)
        .silent_notifications()
}

use application::modules::profile::StoredProfile;
use domain::modules::profile::{AcademicYear, Profile, UniversityRef};
use domain::modules::verification::InstitutionalEmailChallenge;
use time::macros::datetime;

fn profile(university: Option<UniversityRef>, graduation: Option<i32>) -> StoredProfile {
    StoredProfile {
        profile: Profile {
            university,
            graduation_year: graduation.map(|y| AcademicYear::parse(y).unwrap()),
            ..Profile::default()
        },
        full_name_locked: false,
    }
}

fn listed() -> Option<UniversityRef> {
    Some(UniversityRef::Listed(Uuid::from_u128(7)))
}

fn post(path: &str, body: serde_json::Value) -> Request<Body> {
    Request::builder()
        .method(Method::POST)
        .uri(path)
        .header(header::COOKIE, COOKIE)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

fn open_challenge() -> InstitutionalEmailChallenge {
    InstitutionalEmailChallenge::new(
        Uuid::from_u128(9),
        Uuid::from_u128(1),
        "ana@usp.br".into(),
        "h:inst:ana@usp.br:123456".into(),
        datetime!(2026-11-18 12:10 UTC),
    )
}

#[tokio::test]
async fn ac_10_br_12_request_returns_202_and_mails_the_institutional_address() {
    let mut ports = AccountPorts::new().signed_in(AccountStatus::Ativa, false);
    ports
        .profiles
        .expect_find()
        .returning(|_| Ok(Some(profile(listed(), None))));
    ports
        .domains
        .expect_university_for_domain()
        .returning(|_| Ok(Some(Uuid::from_u128(7))));
    ports
        .challenges
        .expect_replace()
        .times(1)
        .returning(|_| Ok(()));
    ports
        .mailer
        .expect_send()
        .withf(|to, _, payload| {
            to.as_str() == "ana@usp.br" && payload.get("code") == Some("123456")
        })
        .times(1)
        .returning(|_, _, _| Ok(()));

    let response = app(ports)
        .oneshot(post(
            "/api/verifications/institutional-email",
            json!({"email": "ana@usp.br"}),
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::ACCEPTED);
}

#[tokio::test]
async fn ac_11_br_12_wrong_university_is_422() {
    let mut ports = signed_in();
    ports
        .profiles
        .expect_find()
        .returning(|_| Ok(Some(profile(listed(), None))));
    ports
        .domains
        .expect_university_for_domain()
        .returning(|_| Ok(Some(Uuid::from_u128(99))));

    let response = app(ports)
        .oneshot(post(
            "/api/verifications/institutional-email",
            json!({"email": "ana@outra.edu.br"}),
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body_of(response).await["title"], "Wrong University");
}

#[tokio::test]
async fn ac_13_br_43_unlisted_domain_is_409_and_the_request_is_recorded() {
    let mut ports = signed_in();
    ports
        .profiles
        .expect_find()
        .returning(|_| Ok(Some(profile(listed(), None))));
    ports
        .domains
        .expect_university_for_domain()
        .returning(|_| Ok(None));
    ports
        .domains
        .expect_record_request()
        .times(1)
        .returning(|_, _, _| Ok(()));

    let response = app(ports)
        .oneshot(post(
            "/api/verifications/institutional-email",
            json!({"email": "ana@nova.edu.br"}),
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::CONFLICT);
    assert_eq!(body_of(response).await["title"], "Domain Not Listed");
}

#[tokio::test]
async fn br_12_request_with_invalid_email_or_without_a_listed_university_is_422() {
    let mut ports = signed_in();
    ports
        .profiles
        .expect_find()
        .returning(|_| Ok(Some(profile(None, None))));
    let app = app(ports);

    let invalid = app
        .clone()
        .oneshot(post(
            "/api/verifications/institutional-email",
            json!({"email": "isso-nao"}),
        ))
        .await
        .unwrap();
    let without_university = app
        .oneshot(post(
            "/api/verifications/institutional-email",
            json!({"email": "ana@usp.br"}),
        ))
        .await
        .unwrap();

    assert_eq!(invalid.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        without_university.status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );
}

#[tokio::test]
async fn ac_10_br_12_confirm_returns_200() {
    let mut ports = signed_in();
    ports
        .profiles
        .expect_find()
        .returning(|_| Ok(Some(profile(listed(), Some(2026)))));
    ports
        .challenges
        .expect_find_open()
        .returning(|_, _| Ok(Some(open_challenge())));
    ports.challenges.expect_save().returning(|_| Ok(()));
    ports
        .verifications
        .expect_insert()
        .times(1)
        .returning(|_, _| Ok(()));
    ports.badges.expect_insert().times(1).returning(|_| Ok(()));

    let response = app(ports)
        .oneshot(post(
            "/api/verifications/institutional-email/confirm",
            json!({"email": "ana@usp.br", "code": "123456"}),
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_of(response).await["status"], "approved");
}

#[tokio::test]
async fn ac_11_br_12_wrong_code_is_422_with_the_attempts_left() {
    let mut ports = signed_in();
    ports
        .profiles
        .expect_find()
        .returning(|_| Ok(Some(profile(listed(), Some(2026)))));
    ports
        .challenges
        .expect_find_open()
        .returning(|_, _| Ok(Some(open_challenge())));
    ports.challenges.expect_save().returning(|_| Ok(()));

    let response = app(ports)
        .oneshot(post(
            "/api/verifications/institutional-email/confirm",
            json!({"email": "ana@usp.br", "code": "000000"}),
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body_of(response).await["attempts_remaining"], 4);
}

#[tokio::test]
async fn br_12_confirm_with_no_open_challenge_is_410_and_a_locked_one_is_429() {
    let mut ports = signed_in();
    ports
        .profiles
        .expect_find()
        .returning(|_| Ok(Some(profile(listed(), Some(2026)))));
    ports.challenges.expect_find_open().returning(|_, email| {
        if email == "ana@usp.br" {
            Ok(None)
        } else {
            let mut locked = open_challenge();
            locked.attempts = 5;
            Ok(Some(locked))
        }
    });
    let app = app(ports);

    let expired = app
        .clone()
        .oneshot(post(
            "/api/verifications/institutional-email/confirm",
            json!({"email": "ana@usp.br", "code": "123456"}),
        ))
        .await
        .unwrap();
    let locked = app
        .oneshot(post(
            "/api/verifications/institutional-email/confirm",
            json!({"email": "ana@ufrj.br", "code": "123456"}),
        ))
        .await
        .unwrap();

    assert_eq!(expired.status(), StatusCode::GONE);
    assert_eq!(locked.status(), StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn br_13_confirm_without_graduation_year_is_422() {
    let mut ports = signed_in();
    ports
        .profiles
        .expect_find()
        .returning(|_| Ok(Some(profile(listed(), None))));

    let response = app(ports)
        .oneshot(post(
            "/api/verifications/institutional-email/confirm",
            json!({"email": "ana@usp.br", "code": "123456"}),
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body_of(response).await["title"], "Graduation Year Required");
}

#[tokio::test]
async fn br_35_institutional_flow_for_a_deactivated_account_is_403() {
    let ports = AccountPorts::new().signed_in(AccountStatus::Desativada, false);

    let response = app(ports)
        .oneshot(post(
            "/api/verifications/institutional-email",
            json!({"email": "ana@usp.br"}),
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}
