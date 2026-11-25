use super::*;
use crate::modules::profile::ProfileError;

#[test]
fn ac_09_br_06_accepts_the_27_states_in_any_case() {
    assert_eq!(BrazilianUf::ALL.len(), 27);
    assert_eq!(BrazilianUf::parse("sp").unwrap().as_str(), "SP");
    assert_eq!(
        BrazilianUf::parse("XX"),
        Err(ProfileError::UnknownUf("XX".into()))
    );
}
