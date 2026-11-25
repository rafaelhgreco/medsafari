use super::*;
use crate::modules::privacy::{
    AuthorRecord, MockPublicAuthorRepository, MockPublishedQuestionsCounter, PrivacyAppError,
};
use crate::shared::MockClock;
use domain::modules::auth::UserId;
use domain::modules::badges::{Badge, BadgeType};
use domain::modules::privacy::{AuthorAccountState, DisplayMode};
use domain::modules::profile::Situation;
use std::sync::Arc;
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

const NOW: OffsetDateTime = datetime!(2026-11-25 10:00 UTC);

fn clock() -> Arc<MockClock> {
    let mut clock = MockClock::new();
    clock.expect_now().returning(|| NOW);
    Arc::new(clock)
}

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
        user_id: UserId(Uuid::from_u128(1)),
        public_id: Uuid::from_u128(500),
        display_mode: mode,
        account,
        full_name: Some("Ana Souza".into()),
        situation: Some(Situation::Medico),
        university: Some("USP".into()),
        badges,
    }
}

fn authors_with(found: Option<AuthorRecord>) -> MockPublicAuthorRepository {
    let mut authors = MockPublicAuthorRepository::new();
    let by_user = found.clone();
    authors
        .expect_find_by_user()
        .returning(move |_| Ok(by_user.clone()));
    authors
        .expect_find_by_public_id()
        .returning(move |_| Ok(found.clone()));
    authors
}

fn service(found: Option<AuthorRecord>, questions: u64) -> GetPublicAuthor {
    let mut counter = MockPublishedQuestionsCounter::new();
    counter.expect_count().returning(move |_| Ok(questions));
    GetPublicAuthor::new(Arc::new(authors_with(found)), Arc::new(counter), clock())
}

#[tokio::test]
async fn ac_47_br_30_public_page_has_profile_data_and_question_count() {
    let found = record(
        DisplayMode::Publico,
        AuthorAccountState::Active,
        vec![badge(BadgeType::Especialista), badge(BadgeType::Mestre)],
    );

    let page = service(Some(found), 12)
        .execute(Uuid::from_u128(500))
        .await
        .unwrap();

    let public = page.display.public.unwrap();
    assert_eq!(public.full_name, "Ana Souza");
    assert_eq!(public.university.as_deref(), Some("USP"));
    assert_eq!(public.badges.len(), 2);
    assert_eq!(page.published_questions, 12);
}

#[tokio::test]
async fn ac_51_br_31_public_page_never_has_crm() {
    let found = record(
        DisplayMode::Publico,
        AuthorAccountState::Active,
        vec![badge(BadgeType::Medico)],
    );

    let page = service(Some(found), 0)
        .execute(Uuid::from_u128(500))
        .await
        .unwrap();

    assert!(!format!("{page:?}").to_lowercase().contains("crm"));
}

#[tokio::test]
async fn ac_49_br_30_public_page_is_not_found_when_hidden_or_deactivated() {
    for found in [
        record(DisplayMode::Oculto, AuthorAccountState::Active, vec![]),
        record(DisplayMode::Publico, AuthorAccountState::Inactive, vec![]),
    ] {
        let result = service(Some(found), 0).execute(Uuid::from_u128(500)).await;

        assert!(matches!(result, Err(PrivacyAppError::NotFound)));
    }
}

#[tokio::test]
async fn ac_49_br_30_unknown_public_id_is_not_found() {
    let result = service(None, 0).execute(Uuid::from_u128(500)).await;

    assert!(matches!(result, Err(PrivacyAppError::NotFound)));
}
