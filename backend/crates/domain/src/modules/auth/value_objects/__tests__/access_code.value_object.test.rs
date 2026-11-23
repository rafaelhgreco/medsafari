use super::*;

#[test]
fn ac_01_br_06_access_code_requires_six_digits() {
    assert_eq!(AccessCode::parse("483920").unwrap().as_str(), "483920");
    assert_eq!(AccessCode::parse("012345").unwrap().as_str(), "012345");
    assert_eq!(
        AccessCode::parse("48392"),
        Err(AuthError::InvalidAccessCode)
    );
    assert_eq!(
        AccessCode::parse("4839201"),
        Err(AuthError::InvalidAccessCode)
    );
    assert_eq!(
        AccessCode::parse("48392a"),
        Err(AuthError::InvalidAccessCode)
    );
    assert_eq!(
        AccessCode::parse("483 920"),
        Err(AuthError::InvalidAccessCode)
    );
}
