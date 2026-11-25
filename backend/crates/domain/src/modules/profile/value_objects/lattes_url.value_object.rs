use crate::modules::profile::ProfileError;

const HOST: &str = "lattes.cnpq.br";
const MAX_LEN: usize = 200;

/// Link do currículo Lattes: só o domínio `lattes.cnpq.br`, em http ou https.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LattesUrl(String);

impl LattesUrl {
    /// Texto ausente ou em branco vira `None`.
    pub fn parse_optional(raw: Option<&str>) -> Result<Option<Self>, ProfileError> {
        let Some(trimmed) = raw.map(str::trim).filter(|text| !text.is_empty()) else {
            return Ok(None);
        };
        let rest = trimmed
            .strip_prefix("https://")
            .or_else(|| trimmed.strip_prefix("http://"))
            .ok_or(ProfileError::InvalidLattesUrl)?;
        let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
        let has_space = trimmed.chars().any(char::is_whitespace);
        if !host.eq_ignore_ascii_case(HOST) || has_space || trimmed.chars().count() > MAX_LEN {
            return Err(ProfileError::InvalidLattesUrl);
        }
        Ok(Some(Self(trimmed.to_string())))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
#[path = "__tests__/lattes_url.value_object.test.rs"]
mod tests;
