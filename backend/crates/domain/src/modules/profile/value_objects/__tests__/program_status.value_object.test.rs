use super::*;
use crate::modules::profile::ProfileError;

#[test]
fn br_06_program_status_round_trips() {
    assert_eq!(ProgramStatus::parse("em_curso"), Ok(ProgramStatus::EmCurso));
    assert_eq!(ProgramStatus::EmCurso.as_str(), "em_curso");
    assert_eq!(
        ProgramStatus::parse("concluida"),
        Ok(ProgramStatus::Concluida)
    );
    assert_eq!(
        ProgramStatus::parse("parada"),
        Err(ProfileError::UnknownProgramStatus("parada".into()))
    );
}
