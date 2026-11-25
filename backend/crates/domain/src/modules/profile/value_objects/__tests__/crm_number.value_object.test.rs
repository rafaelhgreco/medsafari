use super::*;
use crate::modules::profile::ProfileError;

#[test]
fn ac_09_br_06_crm_number_keeps_only_digits() {
    assert_eq!(CrmNumber::parse("12345").unwrap().as_str(), "12345");
    assert_eq!(
        CrmNumber::parse("12.345"),
        Err(ProfileError::InvalidCrmNumber)
    );
    assert_eq!(CrmNumber::parse(""), Err(ProfileError::InvalidCrmNumber));
    assert_eq!(
        CrmNumber::parse("12345678901"),
        Err(ProfileError::InvalidCrmNumber)
    );
}
