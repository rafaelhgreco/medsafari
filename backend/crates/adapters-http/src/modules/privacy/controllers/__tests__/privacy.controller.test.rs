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
    AccountPorts::new()
        .signed_in(AccountStatus::Ativa, false)
        .silent_notifications()
}

use application::modules::privacy::AuthorRecord;
use domain::modules::badges::{Badge, BadgeType};
use domain::modules::privacy::{AuthorAccountState, DisplayMode};
use domain::modules::profile::Situation;

fn badge(kind: BadgeType) -> Badge {
    Badge {
        id: Uuid::nil(),
        kind,
        detail: None,
        verification_id: Uuid::nil(),
        valid_until: None,
        revoked_at: None,
    }
}

fn record(mode: DisplayMode, account: AuthorAccountState, badges: Vec<Badge>) -> AuthorRecord {
    AuthorRecord {
        user_id: domain::modules::auth::UserId(Uuid::from_u128(1)),
        public_id: Uuid::from_u128(500),
        display_mode: mode,
        account,
        full_name: Some("Ana Souza".into()),
        situation: Some(Situation::Medico),
        university: Some("USP".into()),
        badges,
    }
}

#[tokio::test]
async fn ac_46_br_29_public_mode_without_acceptance_is_422() {
    for body in [
        json!({"mode": "publico"}),
        json!({"mode": "publico", "accepted_public_display_terms": "2"}),
    ] {
        let mut ports = signed_in();
        ports.authors.expect_set_display_mode().never();

        let response = send(
            app(ports),
            Method::PUT,
            "/api/privacy/display-mode",
            Some(COOKIE),
            Some(body),
        )
        .await;

        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body_of(response).await["title"], "Consent Required");
    }
}

#[tokio::test]
async fn ac_46_br_29_public_mode_with_the_current_acceptance_returns_204() {
    let mut ports = signed_in();
    ports
        .consent
        .expect_record()
        .withf(|_, version, ip, _| version.as_str() == "3" && ip == "unknown")
        .times(1)
        .returning(|_, _, _, _| Ok(()));
    ports
        .authors
        .expect_set_display_mode()
        .withf(|_, mode| *mode == DisplayMode::Publico)
        .times(1)
        .returning(|_, _| Ok(()));

    let response = send(
        app(ports),
        Method::PUT,
        "/api/privacy/display-mode",
        Some(COOKIE),
        Some(json!({"mode": "publico", "accepted_public_display_terms": "3"})),
    )
    .await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn ac_45_br_29_hidden_mode_needs_no_acceptance() {
    let mut ports = signed_in();
    ports
        .authors
        .expect_set_display_mode()
        .withf(|_, mode| *mode == DisplayMode::Oculto)
        .times(1)
        .returning(|_, _| Ok(()));

    let response = send(
        app(ports),
        Method::PUT,
        "/api/privacy/display-mode",
        Some(COOKIE),
        Some(json!({"mode": "oculto"})),
    )
    .await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn ac_45_br_29_unknown_mode_is_422() {
    let response = send(
        app(signed_in()),
        Method::PUT,
        "/api/privacy/display-mode",
        Some(COOKIE),
        Some(json!({"mode": "amigos"})),
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn ac_50_br_33_preview_returns_both_modes() {
    let mut ports = signed_in();
    ports.authors.expect_find_by_user().returning(|_| {
        Ok(Some(record(
            DisplayMode::Oculto,
            AuthorAccountState::Active,
            vec![badge(BadgeType::Medico)],
        )))
    });

    let response = send(
        app(ports),
        Method::GET,
        "/api/privacy/preview",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    let body = body_of(response).await;
    assert_eq!(body["public_id"], "00000000-0000-0000-0000-0000000001f4");
    assert_eq!(body["public"]["label"], "Ana Souza");
    assert_eq!(body["public"]["public"]["university"], "USP");
    assert_eq!(body["hidden"]["label"], "Autor verificado");
    assert_eq!(body["hidden"]["badge"], "medico");
    assert!(body["hidden"]["public"].is_null());
}

#[tokio::test]
async fn br_35_privacy_routes_are_403_for_a_deactivated_account() {
    let ports = AccountPorts::new().signed_in(AccountStatus::Desativada, false);

    let response = send(
        app(ports),
        Method::GET,
        "/api/privacy/preview",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}
