use super::*;

#[test]
fn ac_03_br_05_email_is_trimmed_and_lowercased() {
    let email = Email::parse("  Ana@Exemplo.COM  ").unwrap();

    assert_eq!(email.as_str(), "ana@exemplo.com");
}

#[test]
fn ac_03_br_05_email_keeps_dots_and_plus() {
    let email = Email::parse("Ana.Maria+Estudo@exemplo.com").unwrap();

    assert_eq!(email.as_str(), "ana.maria+estudo@exemplo.com");
}

#[test]
fn ac_04_br_24_email_rejects_missing_at_and_blank() {
    assert_eq!(Email::parse("sem-arroba"), Err(DomainError::InvalidEmail));
    assert_eq!(Email::parse("   "), Err(DomainError::InvalidEmail));
    assert_eq!(Email::parse("@exemplo.com"), Err(DomainError::InvalidEmail));
    assert_eq!(Email::parse("ana@"), Err(DomainError::InvalidEmail));
    assert_eq!(
        Email::parse("ana@@exemplo.com"),
        Err(DomainError::InvalidEmail)
    );
    assert_eq!(
        Email::parse("ana silva@exemplo.com"),
        Err(DomainError::InvalidEmail)
    );
}

#[test]
fn ac_04_br_24_email_accepts_254_and_rejects_255_chars() {
    let domain = "@exemplo.com";
    let local = |len: usize| "a".repeat(len - domain.len());

    let ok = format!("{}{domain}", local(254));
    let too_long = format!("{}{domain}", local(255));

    assert!(Email::parse(&ok).is_ok());
    assert_eq!(Email::parse(&too_long), Err(DomainError::InvalidEmail));
}
