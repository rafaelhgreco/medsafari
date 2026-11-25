use super::*;

use application::modules::auth::TermsPolicy;

#[test]
fn ac_15_br_13_terms_policy_returns_configured_versions() {
    let policy = EnvTermsPolicy::new("2", "3").unwrap();

    let current = policy.current();

    assert_eq!(current.termos.as_str(), "2");
    assert_eq!(current.privacidade.as_str(), "3");
    assert!(EnvTermsPolicy::new("  ", "3").is_err());
}
