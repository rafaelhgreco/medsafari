use super::*;
use crate::modules::badges::BadgeType;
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

#[test]
fn ac_39_br_08_no_approved_item_means_no_badge() {
    assert!(Badge::primary_badge(&[]).is_none());
}

#[test]
fn ac_40_br_10_primary_badge_follows_order() {
    let badges = vec![
        {
            let mut b = badge(BadgeType::Especialista);
            b.detail = Some("Cardiologia".into());
            b
        },
        badge(BadgeType::Mestre),
    ];

    assert_eq!(
        Badge::primary_badge(&badges).map(|b| b.kind),
        Some(BadgeType::Mestre)
    );
}

#[test]
fn ac_40_br_09_badges_accumulate() {
    let now = datetime!(2026-11-25 10:00 UTC);
    let badges = [badge(BadgeType::Medico), badge(BadgeType::Especialista)];

    assert!(badges.iter().all(|b| b.is_active(now)));
}

#[test]
fn ac_41_br_13_student_badge_expires_after_graduation_year_plus_one() {
    let valid_until = Badge::student_valid_until(2026);
    let mut student = badge(BadgeType::Estudante);
    student.valid_until = Some(valid_until);

    assert_eq!(valid_until, datetime!(2027-12-31 23:59:59 UTC));
    assert!(student.is_active(datetime!(2027-12-31 12:00 UTC)));
    assert!(!student.is_active(datetime!(2028-01-01 00:00 UTC)));
}

#[test]
fn ac_43_br_27_revoked_badge_is_not_active() {
    let mut revoked = badge(BadgeType::Medico);
    revoked.revoked_at = Some(datetime!(2026-11-01 00:00 UTC));

    assert!(!revoked.is_active(datetime!(2026-11-25 10:00 UTC)));
}
