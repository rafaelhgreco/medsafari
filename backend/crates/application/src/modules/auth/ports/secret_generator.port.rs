use domain::modules::auth::AccessCode;

/// Gera os segredos de acesso: token do link e código de 6 dígitos.
#[cfg_attr(any(test, feature = "mocks"), mockall::automock)]
pub trait SecretGenerator: Send + Sync {
    fn token(&self) -> String;
    fn code(&self) -> AccessCode;
}
