//! Fluxos completos da conta sobre Postgres real: perfil, verificação, selos, exibição
//! pública, desativação, exclusão e exportação, passando pelo router de verdade.

mod support;

use adapters_postgres::FlowProbe;
use axum::http::{Method, StatusCode};
use bootstrap::{Job, build_jobs};
use serde_json::json;
use support::*;

const ANA: &str = "ana@exemplo.com";
const STAFF: &str = "equipe@exemplo.com";

#[tokio::test]
async fn ac_15_br_14_crm_approved_end_to_end() {
    let w = world().await;
    let ana = login(&w, ANA).await;
    let staff = login(&w, STAFF).await;
    make_staff(&w, STAFF).await;
    save_profile(&w, &ana, "Ana Souza").await;
    let (_, verification_id) = submit_crm(&w, &ana, "12345", "SP").await;

    let mine = json_of(call(&w, Method::GET, "/api/verifications", Some(&ana), None).await).await;
    let crm = mine
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["item_type"] == "crm")
        .unwrap();
    assert_eq!(crm["status"], "pendente");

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
    assert_eq!(queue[0]["id"], verification_id.as_str());
    let file = call(
        &w,
        Method::GET,
        &format!("/api/staff/verifications/{verification_id}/file"),
        Some(&staff),
        None,
    )
    .await;
    assert_eq!(file.status(), StatusCode::OK);
    assert_eq!(bytes_of(file).await, PDF);

    assert_eq!(
        approve_crm(&w, &staff, &verification_id, "Ana Souza").await,
        StatusCode::NO_CONTENT
    );

    let badges = json_of(call(&w, Method::GET, "/api/badges", Some(&ana), None).await).await;
    assert_eq!(badges["primary"], "especialista");
    let mut kinds: Vec<_> = badges["badges"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["kind"].as_str().unwrap().to_string())
        .collect();
    kinds.sort();
    assert_eq!(kinds, ["especialista", "medico"]);

    let rename = call(
        &w,
        Method::PUT,
        "/api/profile",
        Some(&ana),
        Some(json!({"full_name": "Outra Pessoa", "situation": "medico", "graduation_year": 2020})),
    )
    .await;
    assert_eq!(rename.status(), StatusCode::CONFLICT);
    let profile = json_of(call(&w, Method::GET, "/api/profile", Some(&ana), None).await).await;
    assert_eq!(profile["full_name_locked"], true);

    let notices =
        json_of(call(&w, Method::GET, "/api/notifications", Some(&ana), None).await).await;
    assert!(
        notices
            .as_array()
            .unwrap()
            .iter()
            .any(|n| n["kind"] == "verification_decided")
    );
}

#[tokio::test]
async fn ac_46_br_29_public_page_requires_consent_and_never_shows_the_crm() {
    let w = world().await;
    let ana = login(&w, ANA).await;
    let staff = login(&w, STAFF).await;
    make_staff(&w, STAFF).await;
    save_profile(&w, &ana, "Ana Souza").await;
    let (_, verification_id) = submit_crm(&w, &ana, "12345", "SP").await;
    assert_eq!(
        approve_crm(&w, &staff, &verification_id, "Ana Souza").await,
        StatusCode::NO_CONTENT
    );
    let preview =
        json_of(call(&w, Method::GET, "/api/privacy/preview", Some(&ana), None).await).await;
    let public_id = preview["public_id"].as_str().unwrap().to_string();
    let page = format!("/api/authors/{public_id}");

    assert_eq!(
        call(&w, Method::GET, &page, None, None).await.status(),
        StatusCode::NOT_FOUND
    );
    let refused = call(
        &w,
        Method::PUT,
        "/api/privacy/display-mode",
        Some(&ana),
        Some(json!({"mode": "publico"})),
    )
    .await;
    assert_eq!(refused.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let accepted = call(
        &w,
        Method::PUT,
        "/api/privacy/display-mode",
        Some(&ana),
        Some(json!({"mode": "publico", "accepted_public_display_terms": "1"})),
    )
    .await;
    assert_eq!(accepted.status(), StatusCode::NO_CONTENT);

    let public = call(&w, Method::GET, &page, None, None).await;
    assert_eq!(public.status(), StatusCode::OK);
    let text = String::from_utf8(bytes_of(public).await).unwrap();
    assert!(text.contains("Ana Souza"));
    assert!(text.contains("especialista"));
    assert!(!text.contains("12345"));

    let hidden = call(
        &w,
        Method::PUT,
        "/api/privacy/display-mode",
        Some(&ana),
        Some(json!({"mode": "oculto"})),
    )
    .await;
    assert_eq!(hidden.status(), StatusCode::NO_CONTENT);
    assert_eq!(
        call(&w, Method::GET, &page, None, None).await.status(),
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn ac_53_br_35_deactivate_then_reactivate_end_to_end() {
    let w = world().await;
    let old = login(&w, ANA).await;

    let deactivated = call(
        &w,
        Method::POST,
        "/api/account/deactivate",
        Some(&old),
        None,
    )
    .await;
    assert_eq!(deactivated.status(), StatusCode::NO_CONTENT);
    assert_eq!(
        call(&w, Method::GET, "/api/profile", Some(&old), None)
            .await
            .status(),
        StatusCode::UNAUTHORIZED
    );

    let fresh = login(&w, ANA).await;
    let session =
        json_of(call(&w, Method::GET, "/api/auth/session", Some(&fresh), None).await).await;
    assert_eq!(session["account_status"], "desativada");
    assert_eq!(
        call(&w, Method::GET, "/api/profile", Some(&fresh), None)
            .await
            .status(),
        StatusCode::FORBIDDEN
    );

    let reactivated = call(
        &w,
        Method::POST,
        "/api/account/reactivate",
        Some(&fresh),
        None,
    )
    .await;
    assert_eq!(reactivated.status(), StatusCode::NO_CONTENT);
    assert_eq!(
        call(&w, Method::GET, "/api/profile", Some(&fresh), None)
            .await
            .status(),
        StatusCode::OK
    );
    assert!(
        w.mails
            .kinds()
            .contains(&domain::modules::notifications::NotificationKind::AccountDeactivated)
    );
}

#[tokio::test]
async fn ac_58_br_37_login_cancels_scheduled_deletion() {
    let w = world().await;
    let old = login(&w, ANA).await;

    let scheduled = call(
        &w,
        Method::POST,
        "/api/account/deletion",
        Some(&old),
        Some(json!({"email_confirmation": ANA})),
    )
    .await;
    assert_eq!(scheduled.status(), StatusCode::ACCEPTED);
    assert_eq!(
        call(&w, Method::GET, "/api/profile", Some(&old), None)
            .await
            .status(),
        StatusCode::UNAUTHORIZED
    );

    let fresh = login(&w, ANA).await;

    let session =
        json_of(call(&w, Method::GET, "/api/auth/session", Some(&fresh), None).await).await;
    assert_eq!(session["account_status"], "ativa");
    let due = FlowProbe::new(w.pool.clone())
        .deletion_due_at(ANA)
        .await
        .unwrap();
    assert_eq!(due, None);
}

#[tokio::test]
async fn ac_59_br_38_deletion_job_erases_personal_data_and_keeps_acceptances() {
    let w = world().await;
    let ana = login(&w, ANA).await;
    save_profile(&w, &ana, "Ana Souza").await;
    submit_crm(&w, &ana, "12345", "SP").await;
    let synced = call(
        &w,
        Method::POST,
        "/api/progress/sync",
        Some(&ana),
        Some(json!({
            "schema_version": 1,
            "device_id": "8f1d2c3e-0000-4000-8000-000000000001",
            "attempts": [{
                "attempt_id": "11111111-1111-4111-8111-111111111111",
                "question_id": "q-1",
                "selected_option": "C",
                "is_correct": true,
                "answered_at": "2026-11-15T12:34:56Z"
            }]
        })),
    )
    .await;
    assert_eq!(synced.status(), StatusCode::OK);
    let exported = call(&w, Method::POST, "/api/account/exports", Some(&ana), None).await;
    assert_eq!(exported.status(), StatusCode::ACCEPTED);
    assert!(std::fs::read_dir(&w.storage_dir).unwrap().count() >= 2);
    let scheduled = call(
        &w,
        Method::POST,
        "/api/account/deletion",
        Some(&ana),
        Some(json!({"email_confirmation": ANA})),
    )
    .await;
    assert_eq!(scheduled.status(), StatusCode::ACCEPTED);
    let probe = FlowProbe::new(w.pool.clone());
    probe.make_deletion_due(ANA).await.unwrap();

    let erased = build_jobs(&w.config, w.pool.clone())
        .run(Job::ExecuteDeletions)
        .await
        .unwrap();

    assert_eq!(erased, 1);
    let remaining = probe.remaining_rows().await.unwrap();
    assert_eq!(
        (remaining.users, remaining.profiles, remaining.attempts),
        (0, 0, 0)
    );
    assert_eq!(
        (
            remaining.verifications,
            remaining.data_exports,
            remaining.sessions
        ),
        (0, 0, 0)
    );
    let acceptances = probe.acceptances().await.unwrap();
    assert_eq!(acceptances.len(), 2);
    assert!(acceptances.iter().all(|a| !a.has_owner && a.ip.is_empty()));
    assert_eq!(std::fs::read_dir(&w.storage_dir).unwrap().count(), 0);
    let again = login(&w, ANA).await;
    let profile = json_of(call(&w, Method::GET, "/api/profile", Some(&again), None).await).await;
    assert_eq!(profile["complete"], false);
}

#[tokio::test]
async fn ac_65_br_41_export_rate_limit_end_to_end() {
    let w = world().await;
    let ana = login(&w, ANA).await;
    let bia = login(&w, "bia@exemplo.com").await;

    let first = call(&w, Method::POST, "/api/account/exports", Some(&ana), None).await;
    assert_eq!(first.status(), StatusCode::ACCEPTED);
    let id = json_of(first).await["id"].as_str().unwrap().to_string();
    let second = call(&w, Method::POST, "/api/account/exports", Some(&ana), None).await;
    assert_eq!(second.status(), StatusCode::TOO_MANY_REQUESTS);

    let uri = format!("/api/account/exports/{id}/download");
    let download = call(&w, Method::GET, &uri, Some(&ana), None).await;
    assert_eq!(download.status(), StatusCode::OK);
    let document = json_of(download).await;
    assert_eq!(document["account"]["email"], ANA);
    assert_eq!(
        call(&w, Method::GET, &uri, Some(&bia), None).await.status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        call(&w, Method::GET, &uri, None, None).await.status(),
        StatusCode::UNAUTHORIZED
    );
}
