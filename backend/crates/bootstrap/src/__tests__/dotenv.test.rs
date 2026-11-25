use super::*;
use crate::Config;

const FILE: &str = "# comentário\n\nDATABASE_URL=postgres://u:p@127.0.0.1:5432/db\nAUTH_SECRET=\"com espaço e = sinal\"\nexport TERMS_VERSION=2\nEMPTY=\n";

fn no_process_env(_: &str) -> Option<String> {
    None
}

fn env() -> Env {
    Env::from_reader(FILE.as_bytes()).unwrap()
}

#[test]
fn ac_01_br_02_dotenv_reads_values_comments_quotes_and_export() {
    let env = env();

    assert_eq!(
        env.lookup_with("DATABASE_URL", no_process_env).as_deref(),
        Some("postgres://u:p@127.0.0.1:5432/db")
    );
    assert_eq!(
        env.lookup_with("AUTH_SECRET", no_process_env).as_deref(),
        Some("com espaço e = sinal")
    );
    assert_eq!(
        env.lookup_with("TERMS_VERSION", no_process_env).as_deref(),
        Some("2")
    );
    assert_eq!(
        env.lookup_with("EMPTY", no_process_env).as_deref(),
        Some("")
    );
}

#[test]
fn ac_01_br_02_dotenv_unknown_key_is_none() {
    assert_eq!(env().lookup_with("NAO_EXISTE", no_process_env), None);
}

#[test]
fn ac_01_br_02_process_env_wins_over_the_file() {
    let process = |key: &str| (key == "TERMS_VERSION").then(|| "9".to_string());

    let env = env();

    assert_eq!(
        env.lookup_with("TERMS_VERSION", process).as_deref(),
        Some("9")
    );
    assert_eq!(
        env.lookup_with("DATABASE_URL", process).as_deref(),
        Some("postgres://u:p@127.0.0.1:5432/db")
    );
}

#[test]
fn ac_01_br_02_empty_env_has_no_values() {
    assert_eq!(
        Env::empty().lookup_with("DATABASE_URL", no_process_env),
        None
    );
}

#[test]
fn ac_01_br_02_malformed_dotenv_is_a_config_error() {
    let result = Env::from_reader("isto nao e uma atribuicao valida $$$\n=sem-chave\n".as_bytes());

    assert!(matches!(result, Err(ConfigError::DotEnv(_))));
}

#[test]
fn ac_01_br_13_config_can_be_built_from_dotenv_content() {
    let content = "DATABASE_URL=postgres://u:p@127.0.0.1:5432/db\n\
                   AUTH_SECRET=0123456789abcdef0123456789abcdef\n\
                   TERMS_VERSION=2\nPRIVACY_VERSION=3\nPUBLIC_DISPLAY_TERMS_VERSION=5\nAPP_ENV=dev\nLISTEN_ADDR=127.0.0.1:3100\n";
    let env = Env::from_reader(content.as_bytes()).unwrap();

    let config = Config::from_lookup(|key| env.lookup_with(key, no_process_env)).unwrap();

    assert_eq!(config.listen_addr.port(), 3100);
    assert_eq!(config.privacy_version, "3");
}
