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
        ("PUBLIC_DISPLAY_TERMS_VERSION", "5"),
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

#[test]
fn ac_02_br_01_listens_on_127_0_0_1_3000() {
    use std::net::{IpAddr, Ipv4Addr};

    let config = Config::from_lookup(lookup(&valid())).unwrap();

    assert_eq!(config.listen_addr.ip(), IpAddr::V4(Ipv4Addr::LOCALHOST));
    assert_eq!(config.listen_addr.port(), 3000);
}

#[test]
fn ac_02_br_01_listen_addr_can_be_overridden() {
    let mut pairs = valid();
    pairs.push(("LISTEN_ADDR", "0.0.0.0:8080"));

    let config = Config::from_lookup(lookup(&pairs)).unwrap();

    assert_eq!(config.listen_addr, "0.0.0.0:8080".parse().unwrap());
}

#[test]
fn ac_02_br_01_invalid_listen_addr_is_rejected() {
    for bad in ["nao-e-endereco", "127.0.0.1", "127.0.0.1:99999", ":3000"] {
        let mut pairs = valid();
        pairs.push(("LISTEN_ADDR", bad));

        let error = Config::from_lookup(lookup(&pairs)).unwrap_err();

        assert_eq!(
            error,
            ConfigError::InvalidListenAddr(bad.to_string()),
            "{bad}"
        );
    }
}

#[test]
fn ac_02_br_01_blank_listen_addr_falls_back_to_the_default() {
    let mut pairs = valid();
    pairs.push(("LISTEN_ADDR", "   "));

    let config = Config::from_lookup(lookup(&pairs)).unwrap();

    assert_eq!(config.listen_addr.port(), 3000);
}

#[test]
fn ac_46_br_29_config_requires_the_public_display_terms_version() {
    assert_eq!(
        Config::from_lookup(lookup(&without("PUBLIC_DISPLAY_TERMS_VERSION"))).unwrap_err(),
        ConfigError::Missing("PUBLIC_DISPLAY_TERMS_VERSION")
    );
    let mut blank = without("PUBLIC_DISPLAY_TERMS_VERSION");
    blank.push(("PUBLIC_DISPLAY_TERMS_VERSION", "  "));
    assert_eq!(
        Config::from_lookup(lookup(&blank)).unwrap_err(),
        ConfigError::Missing("PUBLIC_DISPLAY_TERMS_VERSION")
    );
    let config = Config::from_lookup(lookup(&valid())).unwrap();
    assert_eq!(config.public_display_terms_version, "5");
}

#[test]
fn ac_28_br_22_storage_dir_defaults_to_storage_and_can_be_overridden() {
    let config = Config::from_lookup(lookup(&valid())).unwrap();
    assert_eq!(config.storage_dir, std::path::PathBuf::from("./storage"));

    let mut pairs = valid();
    pairs.push(("STORAGE_DIR", "/var/lib/medsafari"));
    let config = Config::from_lookup(lookup(&pairs)).unwrap();
    assert_eq!(
        config.storage_dir,
        std::path::PathBuf::from("/var/lib/medsafari")
    );
}
