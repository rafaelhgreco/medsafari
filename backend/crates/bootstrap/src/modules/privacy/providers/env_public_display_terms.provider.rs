use application::modules::privacy::PublicDisplayTermsPolicy;
use domain::modules::auth::{AuthError, DocumentVersion};

/// Versão vigente do termo de exibição pública, vinda da configuração.
pub struct EnvPublicDisplayTerms {
    current: DocumentVersion,
}

impl EnvPublicDisplayTerms {
    pub fn new(version: &str) -> Result<Self, AuthError> {
        Ok(Self {
            current: DocumentVersion::new(version)?,
        })
    }
}

impl PublicDisplayTermsPolicy for EnvPublicDisplayTerms {
    fn current(&self) -> DocumentVersion {
        self.current.clone()
    }
}

#[cfg(test)]
#[path = "__tests__/env_public_display_terms.provider.test.rs"]
mod tests;
