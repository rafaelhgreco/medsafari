use domain::modules::auth::DocumentVersion;

/// Versões vigentes (ou aceitas) dos dois documentos legais.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermsVersions {
    pub termos: DocumentVersion,
    pub privacidade: DocumentVersion,
}

#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
pub trait TermsPolicy: Send + Sync {
    fn current(&self) -> TermsVersions;
}
