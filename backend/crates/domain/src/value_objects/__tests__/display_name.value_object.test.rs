use super::*;

#[test]
fn ac_19_br_15_display_name_is_optional_and_trimmed() {
    assert_eq!(DisplayName::parse_optional(None), Ok(None));
    assert_eq!(DisplayName::parse_optional(Some("   ")), Ok(None));
    let name = DisplayName::parse_optional(Some("  Ana  "))
        .unwrap()
        .unwrap();

    assert_eq!(name.as_str(), "Ana");
}

#[test]
fn ac_19_br_15_display_name_rejects_81_chars() {
    let ok = "a".repeat(80);
    let too_long = "a".repeat(81);

    assert!(DisplayName::parse_optional(Some(&ok)).unwrap().is_some());
    assert_eq!(
        DisplayName::parse_optional(Some(&too_long)),
        Err(DomainError::InvalidDisplayName)
    );
}
