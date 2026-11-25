#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ProfileError {
    #[error("full name must have between 1 and 120 characters")]
    InvalidFullName,
    #[error("bio must be plain text with at most 500 characters")]
    InvalidBio,
    #[error("lattes link must point to lattes.cnpq.br")]
    InvalidLattesUrl,
    #[error("unknown situation `{0}`")]
    UnknownSituation(String),
    #[error("year must have 4 digits")]
    InvalidYear,
    #[error("CRM number must contain only digits")]
    InvalidCrmNumber,
    #[error("unknown state `{0}`")]
    UnknownUf(String),
    #[error("text must have between 1 and 200 characters")]
    InvalidInstitutionText,
    #[error("unknown program status `{0}`")]
    UnknownProgramStatus(String),
    #[error("unknown postgraduate kind `{0}`")]
    UnknownPostgraduateKind(String),
    #[error("end year cannot be before the start year")]
    InvalidPeriod,
}
