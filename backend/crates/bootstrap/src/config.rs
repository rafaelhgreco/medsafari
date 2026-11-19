//! Configuração lida do ambiente. Nada de regra de negócio.

/// Provedor de e-mail transacional. O piloto só tem o de desenvolvimento (log);
/// o provedor real entra em outra demanda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmailProvider {
    DevLog,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub database_url: String,
    pub app_base_url: String,
    pub auth_secret: String,
    pub terms_version: String,
    pub privacy_version: String,
    pub trusted_ip_header: Option<String>,
    pub email: EmailProvider,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ConfigError {
    #[error("missing or blank environment variable {0}")]
    Missing(&'static str),
    #[error("AUTH_SECRET must have at least 32 characters")]
    SecretTooShort,
    #[error("APP_ENV must be `dev` or `prod`, got `{0}`")]
    InvalidEnv(String),
    #[error(
        "APP_ENV=prod needs a real email provider, which is not available yet; use APP_ENV=dev"
    )]
    NoEmailProvider,
}

const MIN_SECRET_LEN: usize = 32;
const DEFAULT_APP_BASE_URL: &str = "http://localhost:4200";

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let get = |key: &'static str| {
            lookup(key)
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
        };
        let required = |key: &'static str| get(key).ok_or(ConfigError::Missing(key));

        let database_url = required("DATABASE_URL")?;
        let auth_secret = required("AUTH_SECRET")?;
        if auth_secret.chars().count() < MIN_SECRET_LEN {
            return Err(ConfigError::SecretTooShort);
        }
        let terms_version = required("TERMS_VERSION")?;
        let privacy_version = required("PRIVACY_VERSION")?;
        let email = match required("APP_ENV")?.as_str() {
            "dev" => EmailProvider::DevLog,
            "prod" => return Err(ConfigError::NoEmailProvider),
            other => return Err(ConfigError::InvalidEnv(other.to_string())),
        };
        Ok(Self {
            database_url,
            app_base_url: get("APP_BASE_URL").unwrap_or_else(|| DEFAULT_APP_BASE_URL.to_string()),
            auth_secret,
            terms_version,
            privacy_version,
            trusted_ip_header: get("TRUSTED_IP_HEADER"),
            email,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "0123456789abcdef0123456789abcdef";

    fn lookup(pairs: &[(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> + use<> {
        let pairs: Vec<(&'static str, &'static str)> = pairs.to_vec();
        move |key| {
            pairs
                .iter()
                .find(|(name, _)| *name == key)
                .map(|(_, value)| (*value).to_string())
        }
    }

    fn valid() -> Vec<(&'static str, &'static str)> {
        vec![
            (
                "DATABASE_URL",
                "postgres://postgres:postgres@127.0.0.1:5432/postgres",
            ),
            ("AUTH_SECRET", SECRET),
            ("TERMS_VERSION", "2"),
            ("PRIVACY_VERSION", "3"),
            ("APP_ENV", "dev"),
        ]
    }

    fn without(key: &str) -> Vec<(&'static str, &'static str)> {
        valid()
            .into_iter()
            .filter(|(name, _)| *name != key)
            .collect()
    }

    #[test]
    fn ac_01_br_13_config_reads_every_field_with_defaults() {
        let config = Config::from_lookup(lookup(&valid())).unwrap();

        assert_eq!(
            config.database_url,
            "postgres://postgres:postgres@127.0.0.1:5432/postgres"
        );
        assert_eq!(config.auth_secret, SECRET);
        assert_eq!(config.terms_version, "2");
        assert_eq!(config.privacy_version, "3");
        assert_eq!(config.app_base_url, "http://localhost:4200");
        assert_eq!(config.trusted_ip_header, None);
        assert_eq!(config.email, EmailProvider::DevLog);
    }

    #[test]
    fn ac_01_br_02_config_reads_optional_overrides() {
        let mut pairs = valid();
        pairs.push(("APP_BASE_URL", "https://app.exemplo.com"));
        pairs.push(("TRUSTED_IP_HEADER", "x-forwarded-for"));

        let config = Config::from_lookup(lookup(&pairs)).unwrap();

        assert_eq!(config.app_base_url, "https://app.exemplo.com");
        assert_eq!(config.trusted_ip_header.as_deref(), Some("x-forwarded-for"));
    }

    #[test]
    fn ac_01_br_02_config_requires_secret_of_32_chars() {
        let short = "0123456789abcdef0123456789abcde";
        let mut pairs = without("AUTH_SECRET");
        pairs.push(("AUTH_SECRET", short));

        let result = Config::from_lookup(lookup(&pairs));

        assert_eq!(short.len(), 31);
        assert_eq!(result.unwrap_err(), ConfigError::SecretTooShort);
        assert!(Config::from_lookup(lookup(&valid())).is_ok());
    }

    #[test]
    fn ac_01_br_13_config_rejects_missing_terms_versions() {
        assert_eq!(
            Config::from_lookup(lookup(&without("TERMS_VERSION"))).unwrap_err(),
            ConfigError::Missing("TERMS_VERSION")
        );
        let mut blank = without("PRIVACY_VERSION");
        blank.push(("PRIVACY_VERSION", "   "));
        assert_eq!(
            Config::from_lookup(lookup(&blank)).unwrap_err(),
            ConfigError::Missing("PRIVACY_VERSION")
        );
    }

    #[test]
    fn ac_01_br_02_config_requires_database_url_secret_and_env() {
        for key in ["DATABASE_URL", "AUTH_SECRET", "APP_ENV"] {
            let error = Config::from_lookup(lookup(&without(key))).unwrap_err();

            assert_eq!(
                error,
                ConfigError::Missing(match key {
                    "DATABASE_URL" => "DATABASE_URL",
                    "AUTH_SECRET" => "AUTH_SECRET",
                    _ => "APP_ENV",
                })
            );
        }
    }

    #[test]
    fn ac_01_br_02_prod_without_email_provider_is_refused() {
        let mut pairs = without("APP_ENV");
        pairs.push(("APP_ENV", "prod"));

        let error = Config::from_lookup(lookup(&pairs)).unwrap_err();

        assert_eq!(error, ConfigError::NoEmailProvider);
    }

    #[test]
    fn ac_01_br_02_unknown_app_env_is_rejected() {
        let mut pairs = without("APP_ENV");
        pairs.push(("APP_ENV", "staging"));

        let error = Config::from_lookup(lookup(&pairs)).unwrap_err();

        assert_eq!(error, ConfigError::InvalidEnv("staging".to_string()));
    }
}
