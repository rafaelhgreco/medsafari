use super::*;
use crate::modules::profile::ProfileError;

#[test]
fn br_04_year_must_have_four_digits() {
    assert_eq!(AcademicYear::parse(2026).unwrap().value(), 2026);
    assert_eq!(AcademicYear::parse(99), Err(ProfileError::InvalidYear));
    assert_eq!(AcademicYear::parse(12345), Err(ProfileError::InvalidYear));
}
