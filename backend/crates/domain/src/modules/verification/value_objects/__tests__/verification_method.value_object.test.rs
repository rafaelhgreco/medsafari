use super::*;

#[test]
fn br_07_methods_round_trip() {
    for method in [
        VerificationMethod::CarteiraCrm,
        VerificationMethod::EmailInstitucional,
        VerificationMethod::Comprovante,
    ] {
        assert_eq!(VerificationMethod::parse(method.as_str()), Ok(method));
    }
    assert!(VerificationMethod::parse("webservice_cfm").is_err());
}
