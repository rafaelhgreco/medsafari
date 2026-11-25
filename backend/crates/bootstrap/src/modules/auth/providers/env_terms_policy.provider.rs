use application::modules::auth::{TermsPolicy, TermsVersions};
use domain::modules::auth::AuthError;
use domain::modules::auth::DocumentVersion;

/// Versões vigentes dos Termos e da Política, vindas da configuração.
pub struct EnvTermsPolicy {
    current: TermsVersions,
}

impl EnvTermsPolicy {
    pub fn new(termos: &str, privacidade: &str) -> Result<Self, AuthError> {
        Ok(Self {
            current: TermsVersions {
                termos: DocumentVersion::new(termos)?,
                privacidade: DocumentVersion::new(privacidade)?,
            },
        })
    }
}

impl TermsPolicy for EnvTermsPolicy {
    fn current(&self) -> TermsVersions {
        self.current.clone()
    }
}

#[cfg(test)]
#[path = "__tests__/env_terms_policy.provider.test.rs"]
mod tests;
