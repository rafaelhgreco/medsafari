use super::*;
use application::modules::privacy::PublicDisplayTermsPolicy;

#[test]
fn ac_46_br_29_env_terms_version_is_returned() {
    let policy = EnvPublicDisplayTerms::new("5").unwrap();

    assert_eq!(policy.current().as_str(), "5");
}

#[test]
fn ac_46_br_29_env_terms_version_blank_is_rejected() {
    assert!(EnvPublicDisplayTerms::new("  ").is_err());
}
