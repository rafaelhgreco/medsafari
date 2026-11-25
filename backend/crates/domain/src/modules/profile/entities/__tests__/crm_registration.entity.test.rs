use super::*;
use crate::modules::profile::{BrazilianUf, CrmNumber};
use uuid::Uuid;

#[test]
fn ac_09_br_06_profile_allows_many_crm_entries_in_other_ufs() {
    let first = CrmRegistration::new(
        Uuid::from_u128(1),
        CrmNumber::parse("111").unwrap(),
        BrazilianUf::parse("SP").unwrap(),
    );
    let second = CrmRegistration::new(
        Uuid::from_u128(2),
        CrmNumber::parse("222").unwrap(),
        BrazilianUf::parse("RJ").unwrap(),
    );

    assert_ne!(first, second);
    assert_eq!(second.uf.as_str(), "RJ");
}
