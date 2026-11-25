use super::*;
use crate::modules::verification::VerificationError;

#[test]
fn ac_32_br_07_new_item_is_not_sent() {
    assert_eq!(
        VerificationStatus::default(),
        VerificationStatus::NaoEnviado
    );
}

#[test]
fn br_07_status_round_trips_and_rejects_unknown() {
    for status in [
        VerificationStatus::NaoEnviado,
        VerificationStatus::Pendente,
        VerificationStatus::Aprovado,
        VerificationStatus::Recusado,
        VerificationStatus::Revogado,
    ] {
        assert_eq!(VerificationStatus::parse(status.as_str()), Ok(status));
    }
    assert_eq!(
        VerificationStatus::parse("x"),
        Err(VerificationError::UnknownValue("x".into()))
    );
}
