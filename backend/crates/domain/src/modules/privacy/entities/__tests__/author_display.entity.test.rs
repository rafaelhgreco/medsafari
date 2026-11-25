use super::*;
use crate::modules::badges::{Badge, BadgeType};
use crate::modules::privacy::DisplayMode;
use crate::modules::profile::Situation;
use time::macros::datetime;
use uuid::Uuid;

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

fn input(mode: DisplayMode) -> AuthorDisplayInput {
    AuthorDisplayInput {
        mode,
        full_name: Some("Ana Souza".into()),
        situation: Some(Situation::Medico),
        university: Some("USP".into()),
        badges: vec![badge(BadgeType::Medico)],
        stored_badge: None,
        account: AuthorAccountState::Active,
        now: datetime!(2026-11-25 10:00 UTC),
    }
}

#[test]
fn ac_47_br_30_br_31_public_display_never_has_crm() {
    let display = AuthorDisplay::compose(input(DisplayMode::Publico));

    assert_eq!(display.label, "Ana Souza");
    assert_eq!(display.badge, Some(BadgeType::Medico));
    let public = display.public.as_ref().unwrap();
    assert_eq!(public.situation, Some(Situation::Medico));
    assert_eq!(public.university.as_deref(), Some("USP"));
    assert!(!format!("{display:?}").to_lowercase().contains("crm"));
}

#[test]
fn ac_51_br_31_public_author_has_no_crm_field() {
    let display = AuthorDisplay::compose(input(DisplayMode::Publico));

    assert!(
        !format!("{:?}", display.public)
            .to_lowercase()
            .contains("crm")
    );
}

#[test]
fn ac_48_br_30_hidden_without_badge_is_community_author() {
    let mut data = input(DisplayMode::Oculto);
    data.badges.clear();

    let display = AuthorDisplay::compose(data);

    assert_eq!(display.label, "Autor da comunidade");
    assert_eq!(display.badge, None);
    assert!(display.public.is_none());
}

#[test]
fn ac_49_br_32_hidden_with_badge_is_verified_author() {
    let display = AuthorDisplay::compose(input(DisplayMode::Oculto));

    assert_eq!(display.label, "Autor verificado");
    assert_eq!(display.badge, Some(BadgeType::Medico));
    assert!(display.public.is_none());
}

#[test]
fn ac_49_br_32_inactive_account_is_shown_as_hidden() {
    let mut data = input(DisplayMode::Publico);
    data.account = AuthorAccountState::Inactive;

    let display = AuthorDisplay::compose(data);

    assert_eq!(display.label, "Autor verificado");
    assert!(display.public.is_none());
}

#[test]
fn ac_52_br_34_deleted_author_uses_stored_badge_with_note() {
    let mut data = input(DisplayMode::Publico);
    data.account = AuthorAccountState::Deleted;
    data.badges.clear();
    data.stored_badge = Some(BadgeType::Residente);

    let display = AuthorDisplay::compose(data);

    assert_eq!(display.label, "Autor da comunidade");
    assert_eq!(display.badge, Some(BadgeType::Residente));
    assert_eq!(display.badge_note, Some("na data da publicação"));
    assert!(display.public.is_none());
}

#[test]
fn ac_47_br_30_public_page_lists_all_active_badges_and_ignores_revoked() {
    let mut data = input(DisplayMode::Publico);
    let mut revoked = badge(BadgeType::Mestre);
    revoked.revoked_at = Some(datetime!(2026-01-01 00:00 UTC));
    data.badges = vec![
        badge(BadgeType::Especialista),
        badge(BadgeType::Medico),
        revoked,
    ];

    let display = AuthorDisplay::compose(data);

    let public = display.public.unwrap();
    assert_eq!(public.badges.len(), 2);
    assert_eq!(display.badge, Some(BadgeType::Especialista));
}
