use crate::account_test_support::AccountPorts;
use crate::test_support::{COOKIE, body_of, send};

use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use domain::modules::auth::AccountStatus;
use domain::modules::profile::{BrazilianUf, CrmNumber, CrmRegistration};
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

fn crm_list(ports: &mut AccountPorts) {
    ports.crms.expect_list().returning(|_| {
        Ok(vec![CrmRegistration::new(
            Uuid::from_u128(10),
            CrmNumber::parse("12345").unwrap(),
            BrazilianUf::parse("SP").unwrap(),
        )])
    });
}

use application::modules::verification::NewEvidence;
use domain::modules::verification::{
    RejectionReason, Verification, VerificationItemType, VerificationMethod,
};
use time::macros::datetime;

const BOUNDARY: &str = "X-TEST-BOUNDARY";
const PDF: &[u8] = b"%PDF-1.7 comprovante";

fn multipart(fields: &[(&str, &str)], file: Option<(&str, &[u8])>) -> Request<Body> {
    let mut body: Vec<u8> = Vec::new();
    for (name, value) in fields {
        body.extend_from_slice(
            format!(
                "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n"
            )
            .as_bytes(),
        );
    }
    if let Some((content_type, bytes)) = file {
        body.extend_from_slice(
            format!(
                "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"carteira\"\r\nContent-Type: {content_type}\r\n\r\n"
            )
            .as_bytes(),
        );
        body.extend_from_slice(bytes);
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(format!("--{BOUNDARY}--\r\n").as_bytes());
    Request::builder()
        .method(Method::POST)
        .uri("/api/verifications")
        .header(header::COOKIE, COOKIE)
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={BOUNDARY}"),
        )
        .body(Body::from(body))
        .unwrap()
}

fn crm_fields() -> Vec<(&'static str, &'static str)> {
    vec![
        ("item_type", "crm"),
        ("item_id", "00000000-0000-0000-0000-00000000000a"),
    ]
}

fn ready_for_upload() -> AccountPorts {
    let mut ports = signed_in();
    crm_list(&mut ports);
    ports
        .verifications
        .expect_find_open()
        .returning(|_, _, _| Ok(None));
    ports
        .verifications
        .expect_crm_verified_elsewhere()
        .returning(|_, _, _| Ok(false));
    ports.storage.expect_put().returning(|_, _, _| Ok(()));
    ports.verifications.expect_insert().returning(|_, _| Ok(()));
    ports
}

fn empty_lists(ports: &mut AccountPorts) {
    ports.crms.expect_list().returning(|_| Ok(vec![]));
    ports.residencies.expect_list().returning(|_| Ok(vec![]));
    ports.postgraduates.expect_list().returning(|_| Ok(vec![]));
}

#[tokio::test]
async fn ac_14_br_07_upload_returns_201_pending() {
    let mut ports = signed_in();
    crm_list(&mut ports);
    ports
        .verifications
        .expect_find_open()
        .returning(|_, _, _| Ok(None));
    ports
        .verifications
        .expect_crm_verified_elsewhere()
        .returning(|_, _, _| Ok(false));
    ports
        .storage
        .expect_put()
        .withf(|key, bytes, content_type| {
            key.starts_with("evidence-") && bytes == PDF && content_type == "application/pdf"
        })
        .times(1)
        .returning(|_, _, _| Ok(()));
    ports
        .verifications
        .expect_insert()
        .withf(|verification, evidence: &Option<NewEvidence>| {
            verification.item_type == VerificationItemType::Crm && evidence.is_some()
        })
        .times(1)
        .returning(|_, _| Ok(()));

    let response = app(ports)
        .oneshot(multipart(&crm_fields(), Some(("application/pdf", PDF))))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::CREATED);
    assert_eq!(
        body_of(response).await["id"],
        "00000000-0000-0000-0000-00000000002a"
    );
}

#[tokio::test]
async fn ac_28_br_22_upload_with_wrong_content_is_415() {
    let response = app(ready_for_upload())
        .oneshot(multipart(
            &crm_fields(),
            Some((
                "application/pdf",
                &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 1],
            )),
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert_eq!(body_of(response).await["title"], "Unsupported Media Type");
}

#[tokio::test]
async fn ac_28_br_22_upload_just_over_5mb_is_413() {
    let mut big = b"%PDF-".to_vec();
    big.resize(5 * 1024 * 1024 + 1, 0);

    let response = app(ready_for_upload())
        .oneshot(multipart(&crm_fields(), Some(("application/pdf", &big))))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(body_of(response).await["title"], "Payload Too Large");
}

#[tokio::test]
async fn ac_28_br_22_upload_far_over_the_limit_is_413_problem_json() {
    let big = vec![b'%'; 7 * 1024 * 1024];

    let response = app(ready_for_upload())
        .oneshot(multipart(&crm_fields(), Some(("application/pdf", &big))))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(
        response.headers().get(header::CONTENT_TYPE).unwrap(),
        "application/problem+json"
    );
}

#[tokio::test]
async fn ac_28_br_22_upload_without_the_file_or_with_bad_fields_is_422() {
    for (fields, file) in [
        (crm_fields(), None),
        (
            vec![
                ("item_type", "cpf"),
                ("item_id", "00000000-0000-0000-0000-00000000000a"),
            ],
            Some(("application/pdf", PDF)),
        ),
        (
            vec![("item_type", "crm"), ("item_id", "nao-e-uuid")],
            Some(("application/pdf", PDF)),
        ),
        (vec![("item_type", "crm")], Some(("application/pdf", PDF))),
    ] {
        let response = app(ready_for_upload())
            .oneshot(multipart(&fields, file))
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }
}

#[tokio::test]
async fn br_07_upload_for_an_item_of_another_account_is_404() {
    let mut ports = signed_in();
    crm_list(&mut ports);

    let response = app(ports)
        .oneshot(multipart(
            &[
                ("item_type", "crm"),
                ("item_id", "00000000-0000-0000-0000-0000000003e7"),
            ],
            Some(("application/pdf", PDF)),
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn br_07_upload_while_pending_is_409() {
    let mut ports = signed_in();
    crm_list(&mut ports);
    ports.verifications.expect_find_open().returning(|_, _, _| {
        Ok(Some(Verification::submit(
            Uuid::from_u128(5),
            Uuid::from_u128(1),
            VerificationItemType::Crm,
            Uuid::from_u128(10),
            VerificationMethod::CarteiraCrm,
            datetime!(2026-11-18 12:00 UTC),
            false,
        )))
    });

    let response = app(ports)
        .oneshot(multipart(&crm_fields(), Some(("application/pdf", PDF))))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::CONFLICT);
}

#[tokio::test]
async fn ac_24_br_20_residency_upload_needs_the_declaration_date() {
    let mut ports = signed_in();
    ports.residencies.expect_list().returning(|_| {
        Ok(vec![
            domain::modules::profile::Residency::new(
                Uuid::from_u128(11),
                Uuid::nil(),
                domain::modules::profile::InstitutionText::parse("Hospital X").unwrap(),
                domain::modules::profile::AcademicYear::parse(2024).unwrap(),
                None,
                domain::modules::profile::ProgramStatus::EmCurso,
            )
            .unwrap(),
        ])
    });

    let response = app(ports)
        .oneshot(multipart(
            &[
                ("item_type", "residencia"),
                ("item_id", "00000000-0000-0000-0000-00000000000b"),
            ],
            Some(("application/pdf", PDF)),
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn br_35_upload_for_a_deactivated_account_is_403() {
    let ports = AccountPorts::new().signed_in(AccountStatus::Desativada, false);

    let response = app(ports)
        .oneshot(multipart(&crm_fields(), Some(("application/pdf", PDF))))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn ac_32_br_07_list_reports_not_sent() {
    let mut ports = signed_in();
    ports
        .verifications
        .expect_list_for_user()
        .returning(|_| Ok(vec![]));
    empty_lists(&mut ports);

    let response = send(
        app(ports),
        Method::GET,
        "/api/verifications",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    let body = body_of(response).await;
    let items = body.as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert!(
        items
            .iter()
            .all(|item| item["status"] == "nao_enviado" && item["can_resubmit"] == true)
    );
    assert_eq!(items[0]["item_type"], "matricula");
}

#[tokio::test]
async fn ac_31_br_23_list_includes_the_rejection_reason() {
    let mut ports = signed_in();
    crm_list(&mut ports);
    ports.residencies.expect_list().returning(|_| Ok(vec![]));
    ports.postgraduates.expect_list().returning(|_| Ok(vec![]));
    ports.verifications.expect_list_for_user().returning(|_| {
        let rejected = Verification::submit(
            Uuid::from_u128(5),
            Uuid::from_u128(1),
            VerificationItemType::Crm,
            Uuid::from_u128(10),
            VerificationMethod::CarteiraCrm,
            datetime!(2026-11-18 12:00 UTC),
            false,
        )
        .reject(
            RejectionReason::Ilegivel,
            Uuid::nil(),
            datetime!(2026-11-19 12:00 UTC),
        )
        .unwrap();
        Ok(vec![rejected])
    });

    let response = send(
        app(ports),
        Method::GET,
        "/api/verifications",
        Some(COOKIE),
        None,
    )
    .await;

    let body = body_of(response).await;
    let crm = body
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["item_type"] == "crm")
        .unwrap();
    assert_eq!(crm["status"], "recusado");
    assert_eq!(crm["rejection"], "ilegivel");
    assert_eq!(crm["can_resubmit"], true);
    assert_eq!(crm["item_id"], "00000000-0000-0000-0000-00000000000a");
}

#[tokio::test]
async fn ac_32_br_07_list_without_a_session_is_401() {
    let response = send(
        app(AccountPorts::new()),
        Method::GET,
        "/api/verifications",
        None,
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    let _ = json!({});
}
