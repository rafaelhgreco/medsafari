use super::*;
use crate::modules::profile::{AcademicYear, InstitutionText, ProfileError, ProgramStatus};
use uuid::Uuid;

fn year(value: i32) -> AcademicYear {
    AcademicYear::parse(value).unwrap()
}

#[test]
fn br_06_residency_end_year_cannot_precede_start_year() {
    let institution = InstitutionText::parse("Hospital X").unwrap();

    let result = Residency::new(
        Uuid::nil(),
        Uuid::nil(),
        institution,
        year(2024),
        Some(year(2023)),
        ProgramStatus::EmCurso,
    );

    assert_eq!(result, Err(ProfileError::InvalidPeriod));
}

#[test]
fn br_06_residency_in_progress_may_have_an_expected_end() {
    let institution = InstitutionText::parse("Hospital X").unwrap();

    let result = Residency::new(
        Uuid::nil(),
        Uuid::nil(),
        institution,
        year(2024),
        Some(year(2027)),
        ProgramStatus::EmCurso,
    );

    assert!(result.is_ok());
}
