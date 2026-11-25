use super::*;
use crate::modules::profile::ProfileError;

#[test]
fn br_05_free_text_is_trimmed_and_limited_to_200() {
    assert_eq!(
        InstitutionText::parse(" Universidade X ").unwrap().as_str(),
        "Universidade X"
    );
    assert_eq!(
        InstitutionText::parse(" "),
        Err(ProfileError::InvalidInstitutionText)
    );
    assert_eq!(
        InstitutionText::parse(&"a".repeat(201)),
        Err(ProfileError::InvalidInstitutionText)
    );
}
