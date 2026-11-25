use crate::account_test_support::AccountPorts;
use crate::test_support::{COOKIE, body_of, send};

use application::modules::profile::StoredProfile;
use axum::{
    Router,
    http::{Method, StatusCode, header},
};
use domain::modules::auth::AccountStatus;
use domain::modules::profile::{
    AcademicYear, BrazilianUf, CrmNumber, CrmRegistration, FullName, InstitutionText, Postgraduate,
    PostgraduateKind, Profile, ProgramStatus, Residency, Situation, UniversityRef,
};
use serde_json::json;
use uuid::Uuid;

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

fn empty_lists(ports: &mut AccountPorts) {
    ports.crms.expect_list().returning(|_| Ok(vec![]));
    ports.residencies.expect_list().returning(|_| Ok(vec![]));
    ports.postgraduates.expect_list().returning(|_| Ok(vec![]));
}

fn complete_student() -> StoredProfile {
    StoredProfile {
        profile: Profile {
            full_name: Some(FullName::parse("Ana Souza").unwrap()),
            situation: Some(Situation::Estudante),
            university: Some(UniversityRef::Listed(Uuid::from_u128(7))),
            graduation_year: Some(AcademicYear::parse(2028).unwrap()),
            ..Profile::default()
        },
        full_name_locked: false,
    }
}

fn put_body() -> serde_json::Value {
    json!({
        "full_name": "Ana Souza",
        "situation": "estudante",
        "preparing_residency": false,
        "university_id": "00000000-0000-0000-0000-000000000007",
        "admission_year": 2022,
        "graduation_year": 2028
    })
}

#[tokio::test]
async fn ac_01_br_01_get_profile_returns_incomplete_flag() {
    let mut ports = signed_in();
    ports.profiles.expect_find().returning(|_| Ok(None));
    empty_lists(&mut ports);

    let response = send(app(ports), Method::GET, "/api/profile", Some(COOKIE), None).await;

    assert_eq!(response.status(), StatusCode::OK);
    let body = body_of(response).await;
    assert_eq!(body["complete"], false);
    assert_eq!(body["full_name_locked"], false);
    assert_eq!(body["crm_registrations"], json!([]));
}

#[tokio::test]
async fn ac_02_br_02_get_profile_returns_the_stored_fields() {
    let mut ports = signed_in();
    ports
        .profiles
        .expect_find()
        .returning(|_| Ok(Some(complete_student())));
    empty_lists(&mut ports);

    let response = send(app(ports), Method::GET, "/api/profile", Some(COOKIE), None).await;

    let body = body_of(response).await;
    assert_eq!(body["complete"], true);
    assert_eq!(body["profile"]["full_name"], "Ana Souza");
    assert_eq!(body["profile"]["situation"], "estudante");
    assert_eq!(
        body["profile"]["university_id"],
        "00000000-0000-0000-0000-000000000007"
    );
    assert_eq!(body["profile"]["graduation_year"], 2028);
}

#[tokio::test]
async fn ac_09_br_06_get_profile_lists_crm_residency_and_postgraduate_entries() {
    let mut ports = signed_in();
    ports.profiles.expect_find().returning(|_| Ok(None));
    ports.crms.expect_list().returning(|_| {
        Ok(vec![CrmRegistration::new(
            Uuid::from_u128(10),
            CrmNumber::parse("12345").unwrap(),
            BrazilianUf::parse("SP").unwrap(),
        )])
    });
    ports.residencies.expect_list().returning(|_| {
        Ok(vec![
            Residency::new(
                Uuid::from_u128(11),
                Uuid::from_u128(5),
                InstitutionText::parse("Hospital X").unwrap(),
                AcademicYear::parse(2024).unwrap(),
                None,
                ProgramStatus::EmCurso,
            )
            .unwrap(),
        ])
    });
    ports.postgraduates.expect_list().returning(|_| {
        Ok(vec![Postgraduate {
            id: Uuid::from_u128(12),
            kind: PostgraduateKind::Mestrado,
            area: InstitutionText::parse("Cardiologia").unwrap(),
            institution: InstitutionText::parse("USP").unwrap(),
            year: Some(AcademicYear::parse(2022).unwrap()),
            status: ProgramStatus::Concluida,
        }])
    });

    let response = send(app(ports), Method::GET, "/api/profile", Some(COOKIE), None).await;

    let body = body_of(response).await;
    assert_eq!(body["crm_registrations"][0]["number"], "12345");
    assert_eq!(body["crm_registrations"][0]["uf"], "SP");
    assert_eq!(body["residencies"][0]["status"], "em_curso");
    assert_eq!(body["postgraduates"][0]["kind"], "mestrado");
}

#[tokio::test]
async fn ac_02_br_02_put_profile_saves_and_returns_the_summary() {
    let mut ports = signed_in();
    ports.profiles.expect_find().returning(|_| Ok(None));
    ports
        .profiles
        .expect_save()
        .times(1)
        .returning(|_, _| Ok(()));
    ports.universities.expect_exists().returning(|_| Ok(true));

    let response = send(
        app(ports),
        Method::PUT,
        "/api/profile",
        Some(COOKIE),
        Some(put_body()),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    let body = body_of(response).await;
    assert_eq!(body["complete"], true);
    assert_eq!(body["profile"]["full_name"], "Ana Souza");
}

#[tokio::test]
async fn ac_06_br_04_put_profile_oversized_is_422() {
    let mut body = put_body();
    body["full_name"] = json!("a".repeat(121));

    let response = send(
        app(signed_in()),
        Method::PUT,
        "/api/profile",
        Some(COOKIE),
        Some(body),
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert!(problem_json(&response));
}

#[tokio::test]
async fn ac_04_br_03_put_profile_with_unknown_situation_is_422() {
    let mut body = put_body();
    body["situation"] = json!("aposentado");

    let response = send(
        app(signed_in()),
        Method::PUT,
        "/api/profile",
        Some(COOKIE),
        Some(body),
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn ac_22_br_17_put_profile_locked_name_is_409() {
    let mut ports = signed_in();
    ports.profiles.expect_find().returning(|_| {
        Ok(Some(StoredProfile {
            profile: Profile {
                full_name: Some(FullName::parse("Maria Lima").unwrap()),
                ..Profile::default()
            },
            full_name_locked: true,
        }))
    });
    ports.universities.expect_exists().returning(|_| Ok(true));

    let response = send(
        app(ports),
        Method::PUT,
        "/api/profile",
        Some(COOKIE),
        Some(put_body()),
    )
    .await;

    assert_eq!(response.status(), StatusCode::CONFLICT);
    assert!(problem_json(&response));
    assert_eq!(body_of(response).await["title"], "Name Locked");
}

#[tokio::test]
async fn br_05_put_profile_with_an_unknown_university_is_422() {
    let mut ports = signed_in();
    ports.universities.expect_exists().returning(|_| Ok(false));

    let response = send(
        app(ports),
        Method::PUT,
        "/api/profile",
        Some(COOKIE),
        Some(put_body()),
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn br_35_deactivated_principal_gets_403_on_profile() {
    let ports = AccountPorts::new().signed_in(AccountStatus::Desativada, false);

    let response = send(app(ports), Method::GET, "/api/profile", Some(COOKIE), None).await;

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(body_of(response).await["title"], "Account Not Active");
}

#[tokio::test]
async fn ac_01_br_01_profile_without_a_session_is_401() {
    let response = send(
        app(AccountPorts::new()),
        Method::GET,
        "/api/profile",
        None,
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
