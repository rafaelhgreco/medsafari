use super::*;

#[test]
fn ac_16_br_14_non_active_crm_never_grants_badge() {
    assert!(ObservedCrmStatus::parse("ativa").grants_badge());
    assert!(ObservedCrmStatus::parse(" ATIVA ").grants_badge());
    for text in ["cancelada", "suspensa", "cassada", ""] {
        assert!(!ObservedCrmStatus::parse(text).grants_badge());
    }
}

#[test]
fn ac_23_br_18_observed_status_keeps_the_text_seen() {
    assert_eq!(ObservedCrmStatus::parse("Cancelada").as_text(), "cancelada");
}
