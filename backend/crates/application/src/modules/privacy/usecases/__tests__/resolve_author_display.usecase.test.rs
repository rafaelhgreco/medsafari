use super::*;
use crate::modules::privacy::{AuthorRecord, MockPublicAuthorRepository};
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

fn service(found: Option<AuthorRecord>) -> ResolveAuthorDisplay {
    ResolveAuthorDisplay::new(Arc::new(authors_with(found)), clock())
}

fn author() -> UserId {
    UserId(Uuid::from_u128(1))
}

#[tokio::test]
async fn ac_49_br_32_resolve_reflects_the_stored_mode() {
    let hidden = record(
        DisplayMode::Oculto,
        AuthorAccountState::Active,
        vec![badge(BadgeType::Medico)],
    );
    let public = record(
        DisplayMode::Publico,
        AuthorAccountState::Active,
        vec![badge(BadgeType::Medico)],
    );

    let hidden = service(Some(hidden)).execute(author(), None).await.unwrap();
    let public = service(Some(public)).execute(author(), None).await.unwrap();

    assert_eq!(hidden.label, "Autor verificado");
    assert_eq!(public.label, "Ana Souza");
}

#[tokio::test]
async fn ac_48_br_30_resolve_hidden_without_badge() {
    let found = record(DisplayMode::Oculto, AuthorAccountState::Active, vec![]);

    let display = service(Some(found)).execute(author(), None).await.unwrap();

    assert_eq!(display.label, "Autor da comunidade");
    assert_eq!(display.badge, None);
}

#[tokio::test]
async fn ac_52_br_34_resolve_deleted_author_with_stored_badge() {
    let display = service(None)
        .execute(author(), Some(BadgeType::Residente))
        .await
        .unwrap();

    assert_eq!(display.label, "Autor da comunidade");
    assert_eq!(display.badge, Some(BadgeType::Residente));
    assert_eq!(display.badge_note, Some("na data da publicação"));
}
