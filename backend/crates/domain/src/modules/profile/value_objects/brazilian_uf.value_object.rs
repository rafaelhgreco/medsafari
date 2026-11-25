use crate::modules::profile::ProfileError;

/// Uma das 27 unidades da federação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BrazilianUf(&'static str);

impl BrazilianUf {
    pub const ALL: [&'static str; 27] = [
        "AC", "AL", "AP", "AM", "BA", "CE", "DF", "ES", "GO", "MA", "MT", "MS", "MG", "PA", "PB",
        "PR", "PE", "PI", "RJ", "RN", "RS", "RO", "RR", "SC", "SP", "SE", "TO",
    ];

    pub fn parse(raw: &str) -> Result<Self, ProfileError> {
        let upper = raw.trim().to_ascii_uppercase();
        Self::ALL
            .iter()
            .find(|uf| **uf == upper)
            .map(|uf| Self(uf))
            .ok_or_else(|| ProfileError::UnknownUf(raw.trim().to_string()))
    }

    pub fn as_str(&self) -> &'static str {
        self.0
    }
}

#[cfg(test)]
#[path = "__tests__/brazilian_uf.value_object.test.rs"]
mod tests;
