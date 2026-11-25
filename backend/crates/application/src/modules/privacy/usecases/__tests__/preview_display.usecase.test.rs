use super::*;
use crate::modules::auth::Principal;
use crate::modules::privacy::{AuthorRecord, MockPublicAuthorRepository, PrivacyAppError};
use crate::shared::MockClock;
use domain::modules::auth::{AccountStatus, SessionId, UserId};
use domain::modules::badges::{Badge, BadgeType};
use domain::modules::privacy::{AuthorAccountState, DisplayMode};
use domain::modules::profile::Situation;
use std::sync::Arc;
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

const NOW: OffsetDateTime = datetime!(2026-11-25 10:00 UTC);

fn principal(status: AccountStatus) -> Principal {
    Principal {
        user_id: UserId(Uuid::from_u128(1)),
        session_id: SessionId(Uuid::from_u128(2)),
        terms_pending: false,
        account_status: status,
        is_staff: false,
    }
}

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

fn service(found: Option<AuthorRecord>) -> PreviewDisplay {
    PreviewDisplay::new(Arc::new(authors_with(found)), clock())
}

#[tokio::test]
async fn ac_50_br_33_preview_shows_both_modes() {
    let found = record(
        DisplayMode::Oculto,
        AuthorAccountState::Active,
        vec![badge(BadgeType::Medico)],
    );

    let preview = service(Some(found))
        .execute(&principal(AccountStatus::Ativa))
        .await
        .unwrap();

    assert_eq!(preview.public.label, "Ana Souza");
    assert!(preview.public.public.is_some());
    assert_eq!(preview.hidden.label, "Autor verificado");
    assert_eq!(preview.hidden.badge, Some(BadgeType::Medico));
}

#[tokio::test]
async fn ac_50_br_33_preview_of_a_hidden_profile_still_previews_the_public_mode() {
    let found = record(DisplayMode::Oculto, AuthorAccountState::Active, vec![]);

    let preview = service(Some(found))
        .execute(&principal(AccountStatus::Ativa))
        .await
        .unwrap();

    assert_eq!(preview.hidden.label, "Autor da comunidade");
    assert_eq!(preview.public.label, "Ana Souza");
}

#[tokio::test]
async fn br_35_preview_rejects_deactivated_account() {
    let result = service(None)
        .execute(&principal(AccountStatus::Desativada))
        .await;

    assert!(matches!(result, Err(PrivacyAppError::Access(_))));
}

#[tokio::test]
async fn ac_50_br_33_preview_without_a_record_is_not_found() {
    let result = service(None)
        .execute(&principal(AccountStatus::Ativa))
        .await;

    assert!(matches!(result, Err(PrivacyAppError::NotFound)));
}

#[tokio::test]
async fn ac_50_br_33_preview_exposes_the_public_id_so_the_owner_can_share_the_page() {
    let found = record(DisplayMode::Oculto, AuthorAccountState::Active, vec![]);

    let preview = service(Some(found))
        .execute(&principal(AccountStatus::Ativa))
        .await
        .unwrap();

    assert_eq!(preview.public_id, Some(Uuid::from_u128(500)));
}

#[tokio::test]
async fn ac_50_br_33_preview_has_no_public_id_before_the_profile_exists() {
    let mut found = record(DisplayMode::Oculto, AuthorAccountState::Active, vec![]);
    found.public_id = Uuid::nil();

    let preview = service(Some(found))
        .execute(&principal(AccountStatus::Ativa))
        .await
        .unwrap();

    assert_eq!(preview.public_id, None);
}
