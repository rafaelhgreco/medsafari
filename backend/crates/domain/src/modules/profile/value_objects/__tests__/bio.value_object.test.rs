use super::*;
use crate::modules::profile::ProfileError;

#[test]
fn ac_06_br_04_rejects_bio_over_500() {
    let ok = "a".repeat(500);
    let too_long = "a".repeat(501);

    assert!(Bio::parse_optional(Some(&ok)).unwrap().is_some());
    assert_eq!(
        Bio::parse_optional(Some(&too_long)),
        Err(ProfileError::InvalidBio)
    );
}

#[test]
fn br_04_blank_bio_is_absent_and_control_characters_are_refused() {
    assert_eq!(Bio::parse_optional(None), Ok(None));
    assert_eq!(Bio::parse_optional(Some("  ")), Ok(None));
    assert_eq!(
        Bio::parse_optional(Some("a\u{0007}b")),
        Err(ProfileError::InvalidBio)
    );
    assert!(
        Bio::parse_optional(Some("linha 1\nlinha 2"))
            .unwrap()
            .is_some()
    );
}
