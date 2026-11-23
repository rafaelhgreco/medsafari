use application::{TermsPolicy, TermsVersions};
use domain::{DocumentVersion, DomainError};

/// Versões vigentes dos Termos e da Política, vindas da configuração.
pub struct EnvTermsPolicy {
    current: TermsVersions,
}

impl EnvTermsPolicy {
    pub fn new(termos: &str, privacidade: &str) -> Result<Self, DomainError> {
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
#[path = "__tests__/env_terms_policy.test.rs"]
mod tests;
