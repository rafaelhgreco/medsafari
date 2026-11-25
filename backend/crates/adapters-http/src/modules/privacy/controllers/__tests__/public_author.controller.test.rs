use crate::account_test_support::AccountPorts;
use crate::test_support::{body_of, send};

use axum::{
    Router,
    http::{Method, StatusCode, header},
};
use uuid::Uuid;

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

fn public_app(ports: AccountPorts) -> Router {
    crate::public_router(ports.account_api())
}

#[tokio::test]
async fn ac_47_br_30_public_page_has_no_crm_and_needs_no_session() {
    let mut ports = AccountPorts::new();
    ports.authors.expect_find_by_public_id().returning(|_| {
        Ok(Some(record(
            DisplayMode::Publico,
            AuthorAccountState::Active,
            vec![badge(BadgeType::Especialista), badge(BadgeType::Mestre)],
        )))
    });
    ports.questions.expect_count().returning(|_| Ok(12));

    let response = send(
        public_app(ports),
        Method::GET,
        "/api/authors/00000000-0000-0000-0000-0000000001f4",
        None,
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    let body = body_of(response).await;
    assert_eq!(body["full_name"], "Ana Souza");
    assert_eq!(body["situation"], "medico");
    assert_eq!(body["university"], "USP");
    assert_eq!(body["badge"], "mestre");
    assert_eq!(body["badges"].as_array().unwrap().len(), 2);
    assert_eq!(body["published_questions"], 12);
    assert!(!body.to_string().to_lowercase().contains("crm"));
}

#[tokio::test]
async fn ac_49_br_30_public_page_hidden_is_404() {
    let mut ports = AccountPorts::new();
    ports.authors.expect_find_by_public_id().returning(|_| {
        Ok(Some(record(
            DisplayMode::Oculto,
            AuthorAccountState::Active,
            vec![],
        )))
    });

    let response = send(
        public_app(ports),
        Method::GET,
        "/api/authors/00000000-0000-0000-0000-0000000001f4",
        None,
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(
        response.headers().get(header::CONTENT_TYPE).unwrap(),
        "application/problem+json"
    );
}

#[tokio::test]
async fn ac_49_br_30_public_page_of_an_unknown_author_is_404() {
    let mut ports = AccountPorts::new();
    ports
        .authors
        .expect_find_by_public_id()
        .returning(|_| Ok(None));

    let response = send(
        public_app(ports),
        Method::GET,
        "/api/authors/00000000-0000-0000-0000-0000000001f4",
        None,
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
