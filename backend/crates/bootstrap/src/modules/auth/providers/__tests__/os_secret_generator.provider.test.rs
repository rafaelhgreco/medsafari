use super::*;

use application::modules::auth::SecretGenerator;

use domain::modules::auth::AccessCode;

use std::collections::HashSet;

#[test]
fn ac_06_br_09_secret_generator_code_is_always_six_digits() {
    let secrets = OsSecretGenerator;

    for _ in 0..2000 {
        let code = secrets.code();

        assert_eq!(code.as_str().len(), 6);
        assert!(AccessCode::parse(code.as_str()).is_ok());
    }
}

#[test]
fn ac_20_br_10_secret_generator_tokens_are_unique_and_url_safe() {
    let secrets = OsSecretGenerator;

    let tokens: HashSet<String> = (0..500).map(|_| secrets.token()).collect();

    assert_eq!(tokens.len(), 500);
    for token in &tokens {
        assert_eq!(token.len(), 43);
        assert!(
            token
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        );
    }
}
