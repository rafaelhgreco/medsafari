use super::*;
use crate::modules::profile::ProfileError;

#[test]
fn ac_04_br_03_rejects_unknown_situation() {
    assert_eq!(
        Situation::parse("aposentado"),
        Err(ProfileError::UnknownSituation("aposentado".into()))
    );
}

#[test]
fn br_03_four_situations_round_trip_and_only_students_are_not_physicians() {
    for (text, physician) in [
        ("estudante", false),
        ("medico", true),
        ("residente", true),
        ("especialista", true),
    ] {
        let situation = Situation::parse(text).unwrap();

        assert_eq!(situation.as_str(), text);
        assert_eq!(situation.is_physician(), physician);
    }
}
