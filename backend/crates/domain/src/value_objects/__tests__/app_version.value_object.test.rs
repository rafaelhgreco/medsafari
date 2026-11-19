use super::*;

#[test]
fn ac_04_br_03_app_version_accepts_non_empty_text() {
    let version = AppVersion::new("1.2.3").unwrap();

    assert_eq!(version.as_str(), "1.2.3");
}

#[test]
fn ac_04_br_03_app_version_rejects_empty_text() {
    assert_eq!(AppVersion::new(""), Err(DomainError::EmptyVersion));
}

#[test]
fn ac_04_br_03_app_version_rejects_blank_text() {
    assert_eq!(AppVersion::new("   "), Err(DomainError::EmptyVersion));
}
