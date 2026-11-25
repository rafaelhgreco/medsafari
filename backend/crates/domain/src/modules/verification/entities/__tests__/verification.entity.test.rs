use super::*;
use crate::modules::verification::{
    ObservedCrmStatus, RejectionReason, VerificationItemType, VerificationMethod,
    VerificationStatus,
};
use time::macros::datetime;
use uuid::Uuid;

fn pending(at: time::OffsetDateTime) -> Verification {
    Verification::submit(
        Uuid::from_u128(1),
        Uuid::from_u128(2),
        VerificationItemType::Crm,
        Uuid::from_u128(3),
        VerificationMethod::CarteiraCrm,
        at,
        false,
    )
}

#[test]
fn ac_14_br_07_submitted_is_pending() {
    let verification = pending(datetime!(2026-11-02 10:00 UTC));

    assert_eq!(verification.status, VerificationStatus::Pendente);
}

#[test]
fn ac_34_br_24_decision_records_who_and_when() {
    let decider = Uuid::from_u128(9);
    let at = datetime!(2026-11-03 09:00 UTC);

    let approved = pending(datetime!(2026-11-02 10:00 UTC))
        .approve(decider, at)
        .unwrap();

    assert_eq!(approved.status, VerificationStatus::Aprovado);
    assert_eq!(approved.decided_by, Some(decider));
    assert_eq!(approved.decided_at, Some(at));
}

#[test]
fn ac_36_br_23_reject_requires_reason() {
    let rejected = pending(datetime!(2026-11-02 10:00 UTC))
        .reject(
            RejectionReason::Ilegivel,
            Uuid::nil(),
            datetime!(2026-11-03 09:00 UTC),
        )
        .unwrap();

    assert_eq!(rejected.status, VerificationStatus::Recusado);
    assert_eq!(rejected.rejection, Some(RejectionReason::Ilegivel));
}

#[test]
fn ac_43_br_27_revoke_requires_reason() {
    let approved = pending(datetime!(2026-11-02 10:00 UTC))
        .approve(Uuid::nil(), datetime!(2026-11-03 09:00 UTC))
        .unwrap();

    assert_eq!(
        approved
            .clone()
            .revoke("  ", datetime!(2026-12-01 09:00 UTC)),
        Err(VerificationError::MissingReason)
    );
    let revoked = approved
        .revoke("situação cancelada", datetime!(2026-12-01 09:00 UTC))
        .unwrap();
    assert_eq!(revoked.status, VerificationStatus::Revogado);
    assert_eq!(revoked.reason.as_deref(), Some("situação cancelada"));
}

#[test]
fn br_07_only_pending_can_be_decided_and_only_approved_can_be_revoked() {
    let at = datetime!(2026-11-03 09:00 UTC);
    let approved = pending(at).approve(Uuid::nil(), at).unwrap();

    assert!(matches!(
        approved.clone().approve(Uuid::nil(), at),
        Err(VerificationError::InvalidTransition { .. })
    ));
    assert!(matches!(
        pending(at).revoke("x", at),
        Err(VerificationError::InvalidTransition { .. })
    ));
}

#[test]
fn ac_38_br_26_pending_over_seven_business_days_is_overdue() {
    let submitted = datetime!(2026-11-02 10:00 UTC); // segunda-feira
    let verification = pending(submitted);

    assert!(!verification.is_overdue(datetime!(2026-11-11 10:00 UTC))); // 7 dias úteis depois
    assert!(verification.is_overdue(datetime!(2026-11-12 10:00 UTC))); // 8 dias úteis depois
}

#[test]
fn ac_38_br_26_weekends_do_not_count_toward_the_deadline() {
    let submitted = datetime!(2026-11-06 10:00 UTC); // sexta-feira

    let verification = pending(submitted);

    assert!(!verification.is_overdue(datetime!(2026-11-15 10:00 UTC))); // 5 úteis (sáb e dom fora)
    assert!(verification.is_overdue(datetime!(2026-11-18 10:00 UTC)));
}

#[test]
fn ac_38_br_26_decided_verification_is_never_overdue() {
    let at = datetime!(2026-11-02 10:00 UTC);
    let approved = pending(at).approve(Uuid::nil(), at).unwrap();

    assert!(!approved.is_overdue(datetime!(2027-01-01 10:00 UTC)));
}

#[test]
fn ac_25_br_20_declaration_older_than_90_days_is_expired() {
    let now = datetime!(2026-11-25 10:00 UTC);

    assert!(Verification::residency_declaration_is_fresh(
        datetime!(2026-08-27 10:00 UTC),
        now
    ));
    assert!(!Verification::residency_declaration_is_fresh(
        datetime!(2026-08-26 09:00 UTC),
        now
    ));
}

#[test]
fn ac_23_br_18_crm_check_keeps_only_status_and_specialties() {
    let at = datetime!(2026-11-02 10:00 UTC);

    let checked = pending(at).with_check(
        ObservedCrmStatus::parse("ativa"),
        vec!["Cardiologia".to_string()],
    );

    assert_eq!(
        checked
            .observed_status
            .as_ref()
            .map(ObservedCrmStatus::as_text),
        Some("ativa")
    );
    assert_eq!(
        checked.observed_specialties,
        vec!["Cardiologia".to_string()]
    );
}

#[test]
fn ac_10_br_12_automatic_approval_has_no_decider() {
    let at = datetime!(2026-11-03 09:00 UTC);

    let approved = pending(datetime!(2026-11-02 10:00 UTC))
        .approve_automatic(at)
        .unwrap();

    assert_eq!(approved.status, VerificationStatus::Aprovado);
    assert_eq!(approved.decided_by, None);
    assert_eq!(approved.decided_at, Some(at));
}
