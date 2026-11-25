use super::*;

#[test]
fn br_07_item_types_round_trip() {
    for kind in [
        VerificationItemType::Matricula,
        VerificationItemType::Crm,
        VerificationItemType::Especialista,
        VerificationItemType::Residencia,
        VerificationItemType::Pos,
    ] {
        assert_eq!(VerificationItemType::parse(kind.as_str()), Ok(kind));
    }
    assert!(VerificationItemType::parse("cpf").is_err());
}
