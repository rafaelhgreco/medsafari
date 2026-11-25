use super::*;
use crate::modules::profile::{AcademicYear, FullName, InstitutionText, Situation};
use uuid::Uuid;

fn student() -> Profile {
    Profile {
        full_name: Some(FullName::parse("Ana Souza").unwrap()),
        situation: Some(Situation::Estudante),
        university: Some(UniversityRef::Listed(Uuid::nil())),
        ..Profile::default()
    }
}

#[test]
fn ac_01_br_01_empty_profile_is_incomplete() {
    assert!(!Profile::default().is_complete());
}

#[test]
fn ac_02_br_02_student_with_name_situation_university_is_complete() {
    assert!(student().is_complete());
}

#[test]
fn ac_03_br_02_doctor_without_graduation_year_is_incomplete() {
    let mut profile = student();
    profile.situation = Some(Situation::Medico);

    assert!(!profile.is_complete());

    profile.graduation_year = Some(AcademicYear::parse(2020).unwrap());

    assert!(profile.is_complete());
}

#[test]
fn ac_08_br_05_foreign_university_is_accepted() {
    let mut profile = student();
    profile.university = Some(UniversityRef::Foreign(
        InstitutionText::parse("Universidad de Buenos Aires").unwrap(),
    ));

    assert!(profile.is_complete());
}

#[test]
fn ac_05_br_03_preparing_residency_does_not_change_completeness() {
    let mut profile = student();
    profile.preparing_residency = true;

    assert!(profile.is_complete());
}
