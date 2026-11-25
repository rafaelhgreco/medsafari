//! Fluxos da equipe sobre Postgres real: conflito de CRM, recusa com motivo, revogação e fraude.

mod support;

use adapters_postgres::FlowProbe;
use axum::http::{Method, StatusCode};
use serde_json::json;
use support::*;

const ANA: &str = "ana@exemplo.com";
const BIA: &str = "bia@exemplo.com";
const STAFF: &str = "equipe@exemplo.com";

#[tokio::test]
async fn ac_19_br_15_second_account_gets_conflict_and_the_rejection_reaches_the_user() {
    let w = world().await;
    let ana = login(&w, ANA).await;
    let bia = login(&w, BIA).await;
    let staff = login(&w, STAFF).await;
    make_staff(&w, STAFF).await;
    save_profile(&w, &ana, "Ana Souza").await;
    let (_, ana_request) = submit_crm(&w, &ana, "12345", "SP").await;
    assert_eq!(
        approve_crm(&w, &staff, &ana_request, "Ana Souza").await,
        StatusCode::NO_CONTENT
    );

    let (_, bia_request) = submit_crm(&w, &bia, "12345", "SP").await;

    let queue = json_of(
        call(
            &w,
            Method::GET,
            "/api/staff/verifications",
            Some(&staff),
            None,
        )
        .await,
    )
    .await;
    assert_eq!(queue.as_array().unwrap().len(), 1);
    assert_eq!(queue[0]["crm_conflict"], true);
    assert_eq!(
        approve_crm(&w, &staff, &bia_request, "Bia Lima").await,
        StatusCode::CONFLICT
    );
    let rejected = call(
        &w,
        Method::POST,
        &format!("/api/staff/verifications/{bia_request}/reject"),
        Some(&staff),
        Some(json!({"reason": "nome_diferente"})),
    )
    .await;
    assert_eq!(rejected.status(), StatusCode::NO_CONTENT);
    let mine = json_of(call(&w, Method::GET, "/api/verifications", Some(&bia), None).await).await;
    let crm = mine
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["item_type"] == "crm")
        .unwrap();
    assert_eq!(crm["status"], "recusado");
    assert_eq!(crm["rejection"], "nome_diferente");
    assert_eq!(crm["can_resubmit"], true);
    let badges = json_of(call(&w, Method::GET, "/api/badges", Some(&bia), None).await).await;
    assert_eq!(badges["badges"], json!([]));
}

#[tokio::test]
async fn ac_43_br_27_revoke_removes_the_badges_and_notifies_the_user() {
    let w = world().await;
    let ana = login(&w, ANA).await;
    let staff = login(&w, STAFF).await;
    make_staff(&w, STAFF).await;
    save_profile(&w, &ana, "Ana Souza").await;
    let (_, request) = submit_crm(&w, &ana, "12345", "SP").await;
    assert_eq!(
        approve_crm(&w, &staff, &request, "Ana Souza").await,
        StatusCode::NO_CONTENT
    );

    let blank = call(
        &w,
        Method::POST,
        &format!("/api/staff/verifications/{request}/revoke"),
        Some(&staff),
        Some(json!({"reason": " "})),
    )
    .await;
    assert_eq!(blank.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let revoked = call(
        &w,
        Method::POST,
        &format!("/api/staff/verifications/{request}/revoke"),
        Some(&staff),
        Some(json!({"reason": "situação cancelada", "observed_status": "cancelada"})),
    )
    .await;
    assert_eq!(revoked.status(), StatusCode::NO_CONTENT);

    let badges = json_of(call(&w, Method::GET, "/api/badges", Some(&ana), None).await).await;
    assert_eq!(badges["badges"], json!([]));
    let notices =
        json_of(call(&w, Method::GET, "/api/notifications", Some(&ana), None).await).await;
    let revoked_notice = notices
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["kind"] == "badge_revoked")
        .expect("a revocation notice");
    assert_eq!(revoked_notice["payload"]["reason"], "situação cancelada");
}

#[tokio::test]
async fn ac_44_br_28_fraud_suspends_account_and_blocks_login() {
    let w = world().await;
    let ana = login(&w, ANA).await;
    let staff = login(&w, STAFF).await;
    make_staff(&w, STAFF).await;
    save_profile(&w, &ana, "Ana Souza").await;
    let (_, request) = submit_crm(&w, &ana, "12345", "SP").await;
    assert_eq!(
        approve_crm(&w, &staff, &request, "Ana Souza").await,
        StatusCode::NO_CONTENT
    );
    let review = json_of(
        call(
            &w,
            Method::GET,
            &format!("/api/staff/verifications/{request}"),
            Some(&staff),
            None,
        )
        .await,
    )
    .await;
    let owner = review["verification"]["user_id"]
        .as_str()
        .unwrap()
        .to_string();

    let fraud = call(
        &w,
        Method::POST,
        &format!("/api/staff/users/{owner}/fraud"),
        Some(&staff),
        Some(json!({"note": "carteira falsificada"})),
    )
    .await;
    assert_eq!(fraud.status(), StatusCode::NO_CONTENT);

    assert_eq!(
        call(&w, Method::GET, "/api/badges", Some(&ana), None)
            .await
            .status(),
        StatusCode::UNAUTHORIZED
    );
    let blocked = login_response(&w, ANA).await;
    assert_eq!(blocked.status(), StatusCode::FORBIDDEN);
    assert!(
        blocked
            .headers()
            .get(axum::http::header::SET_COOKIE)
            .is_none()
    );
    let active = FlowProbe::new(w.pool.clone())
        .active_badges()
        .await
        .unwrap();
    assert_eq!(active, 0);
}

#[tokio::test]
async fn ac_35_br_24_a_regular_user_cannot_reach_the_staff_routes() {
    let w = world().await;
    let ana = login(&w, ANA).await;

    for uri in ["/api/staff/verifications", "/api/staff/domain-requests"] {
        let response = call(&w, Method::GET, uri, Some(&ana), None).await;

        assert_eq!(response.status(), StatusCode::FORBIDDEN, "{uri}");
    }
}
