use super::*;
use crate::modules::profile::ProfileError;

#[test]
fn ac_06_br_04_rejects_name_over_120() {
    let ok = "a".repeat(120);
    let too_long = "a".repeat(121);

    assert!(FullName::parse(&ok).is_ok());
    assert_eq!(
        FullName::parse(&too_long),
        Err(ProfileError::InvalidFullName)
    );
}

#[test]
fn br_02_name_is_trimmed_and_cannot_be_blank() {
    assert_eq!(
        FullName::parse("  Ana Souza ").unwrap().as_str(),
        "Ana Souza"
    );
    assert_eq!(FullName::parse("   "), Err(ProfileError::InvalidFullName));
}
