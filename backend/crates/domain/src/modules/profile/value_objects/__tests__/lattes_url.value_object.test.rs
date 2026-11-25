use super::*;
use crate::modules::profile::ProfileError;

#[test]
fn ac_07_br_04_rejects_non_lattes_host() {
    assert_eq!(
        LattesUrl::parse_optional(Some("https://exemplo.com/cv")),
        Err(ProfileError::InvalidLattesUrl)
    );
    assert_eq!(
        LattesUrl::parse_optional(Some("https://lattes.cnpq.br.evil.com/1")),
        Err(ProfileError::InvalidLattesUrl)
    );
    assert_eq!(
        LattesUrl::parse_optional(Some("ftp://lattes.cnpq.br/1")),
        Err(ProfileError::InvalidLattesUrl)
    );
}

#[test]
fn br_04_accepts_lattes_links_and_blank_means_absent() {
    let url = LattesUrl::parse_optional(Some("http://lattes.cnpq.br/1234567890"))
        .unwrap()
        .unwrap();

    assert_eq!(url.as_str(), "http://lattes.cnpq.br/1234567890");
    assert_eq!(LattesUrl::parse_optional(Some(" ")), Ok(None));
}
