use domain::modules::auth::DocumentVersion;

/// Versão vigente do termo de exibição pública.
#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
pub trait PublicDisplayTermsPolicy: Send + Sync {
    fn current(&self) -> DocumentVersion;
}
