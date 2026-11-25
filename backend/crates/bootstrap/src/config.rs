//! Configuração lida do ambiente. Nada de regra de negócio.

use std::net::SocketAddr;
use std::path::PathBuf;

use crate::dotenv::Env;

/// Endereço de escuta padrão; `LISTEN_ADDR` o substitui.
pub const DEFAULT_LISTEN_ADDR: &str = "127.0.0.1:3000";

/// Provedor de e-mail transacional. O piloto só tem o de desenvolvimento (log);
/// o provedor real entra em outra demanda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmailProvider {
    DevLog,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub listen_addr: SocketAddr,
    pub database_url: String,
    pub app_base_url: String,
    pub auth_secret: String,
    pub terms_version: String,
    pub privacy_version: String,
    /// Versão vigente do termo de exibição pública.
    pub public_display_terms_version: String,
    /// Pasta privada dos comprovantes e das exportações.
    pub storage_dir: PathBuf,
    pub trusted_ip_header: Option<String>,
    pub email: EmailProvider,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ConfigError {
    #[error("missing or blank environment variable {0}")]
    Missing(&'static str),
    #[error("LISTEN_ADDR must be an address like 127.0.0.1:3000, got `{0}`")]
    InvalidListenAddr(String),
    #[error("could not read the .env file: {0}")]
    DotEnv(String),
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
const DEFAULT_STORAGE_DIR: &str = "./storage";

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        let env = Env::load()?;
        Self::from_lookup(|key| env.get(key))
    }

    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let get = |key: &'static str| {
            lookup(key)
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
        };
        let required = |key: &'static str| get(key).ok_or(ConfigError::Missing(key));

        let listen_raw = get("LISTEN_ADDR").unwrap_or_else(|| DEFAULT_LISTEN_ADDR.to_string());
        let listen_addr: SocketAddr = listen_raw
            .parse()
            .map_err(|_| ConfigError::InvalidListenAddr(listen_raw.clone()))?;
        let database_url = required("DATABASE_URL")?;
        let auth_secret = required("AUTH_SECRET")?;
        if auth_secret.chars().count() < MIN_SECRET_LEN {
            return Err(ConfigError::SecretTooShort);
        }
        let terms_version = required("TERMS_VERSION")?;
        let privacy_version = required("PRIVACY_VERSION")?;
        let public_display_terms_version = required("PUBLIC_DISPLAY_TERMS_VERSION")?;
        let email = match required("APP_ENV")?.as_str() {
            "dev" => EmailProvider::DevLog,
            "prod" => return Err(ConfigError::NoEmailProvider),
            other => return Err(ConfigError::InvalidEnv(other.to_string())),
        };
        Ok(Self {
            listen_addr,
            database_url,
            app_base_url: get("APP_BASE_URL").unwrap_or_else(|| DEFAULT_APP_BASE_URL.to_string()),
            auth_secret,
            terms_version,
            privacy_version,
            public_display_terms_version,
            storage_dir: PathBuf::from(
                get("STORAGE_DIR").unwrap_or_else(|| DEFAULT_STORAGE_DIR.to_string()),
            ),
            trusted_ip_header: get("TRUSTED_IP_HEADER"),
            email,
        })
    }
}

#[cfg(test)]
#[path = "__tests__/config.test.rs"]
mod tests;
