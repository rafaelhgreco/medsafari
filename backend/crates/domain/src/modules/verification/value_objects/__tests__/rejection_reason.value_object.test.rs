use super::*;

#[test]
fn ac_36_br_23_reasons_come_from_a_fixed_list() {
    for reason in [
        RejectionReason::Ilegivel,
        RejectionReason::DocumentoVencido,
        RejectionReason::NomeDiferente,
        RejectionReason::DocumentoNaoAceito,
        RejectionReason::Outro,
    ] {
        assert_eq!(RejectionReason::parse(reason.as_str()), Ok(reason));
    }
    assert!(RejectionReason::parse("porque sim").is_err());
}
