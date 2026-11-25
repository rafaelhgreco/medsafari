use super::*;

#[test]
fn ac_67_br_42_decision_notifies_email_and_site() {
    assert_eq!(
        NotificationKind::VerificationDecided.channels(),
        &[Channel::Email, Channel::Site]
    );
}

#[test]
fn ac_68_br_42_receipt_notifies_site_only() {
    assert_eq!(NotificationKind::ProofReceived.channels(), &[Channel::Site]);
}

#[test]
fn ac_69_br_42_display_mode_changed_notifies_site_only() {
    assert_eq!(
        NotificationKind::DisplayModeChanged.channels(),
        &[Channel::Site]
    );
}

#[test]
fn ac_42_br_13_expiring_badge_notifies_email_and_site() {
    assert_eq!(
        NotificationKind::StudentBadgeExpiring.channels(),
        &[Channel::Email, Channel::Site]
    );
}

#[test]
fn ac_54_br_35_only_account_events_survive_deactivation() {
    assert!(NotificationKind::AccountDeactivated.account_related());
    assert!(NotificationKind::DeletionScheduled.account_related());
    assert!(NotificationKind::DeletionCompleted.account_related());
    assert!(NotificationKind::ExportReady.account_related());
    assert!(!NotificationKind::VerificationDecided.account_related());
    assert!(!NotificationKind::BadgeRevoked.account_related());
}

#[test]
fn br_42_every_kind_round_trips_through_text() {
    for kind in NotificationKind::ALL {
        assert_eq!(NotificationKind::parse(kind.as_str()), Some(kind));
    }
    assert_eq!(NotificationKind::ALL.len(), 10);
}
