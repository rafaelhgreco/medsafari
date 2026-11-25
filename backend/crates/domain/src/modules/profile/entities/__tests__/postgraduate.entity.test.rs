use super::*;
use crate::modules::profile::{AcademicYear, InstitutionText, ProgramStatus};
use uuid::Uuid;

fn postgraduate(status: ProgramStatus) -> Postgraduate {
    Postgraduate {
        id: Uuid::nil(),
        kind: PostgraduateKind::Mestrado,
        area: InstitutionText::parse("Cardiologia").unwrap(),
        institution: InstitutionText::parse("USP").unwrap(),
        year: Some(AcademicYear::parse(2022).unwrap()),
        status,
    }
}

#[test]
fn ac_27_br_21_in_progress_postgraduate_does_not_qualify() {
    assert!(!postgraduate(ProgramStatus::EmCurso).qualifies_for_badge());
}

#[test]
fn ac_26_br_21_completed_postgraduate_qualifies() {
    assert!(postgraduate(ProgramStatus::Concluida).qualifies_for_badge());
}

#[test]
fn br_21_postgraduate_kind_round_trips() {
    assert_eq!(
        PostgraduateKind::parse("doutorado"),
        Ok(PostgraduateKind::Doutorado)
    );
    assert_eq!(PostgraduateKind::Mestrado.as_str(), "mestrado");
}
