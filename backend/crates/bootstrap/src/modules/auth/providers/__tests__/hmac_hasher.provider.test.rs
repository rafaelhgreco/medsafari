use super::*;

use application::modules::auth::TokenHasher;

const SECRET: &str = "0123456789abcdef0123456789abcdef";

#[test]
fn ac_01_br_06_hmac_is_deterministic_and_secret_dependent() {
    let hasher = HmacHasher::new(SECRET);
    let other = HmacHasher::new("fedcba9876543210fedcba9876543210");

    let hash = hasher.hash("483920");

    assert_eq!(hash, hasher.hash("483920"));
    assert_ne!(hash, hasher.hash("483921"));
    assert_ne!(hash, other.hash("483920"));
    assert_ne!(hash, "483920");
    assert_eq!(hash.len(), 64);
    assert!(hash.chars().all(|c| c.is_ascii_hexdigit()));
}

#[test]
fn ac_01_br_06_hmac_matches_is_false_for_other_value() {
    let hasher = HmacHasher::new(SECRET);
    let hash = hasher.hash("483920");

    assert!(hasher.matches("483920", &hash));
    assert!(!hasher.matches("483921", &hash));
    assert!(!hasher.matches("483920", "nao-e-hex"));
    assert!(!hasher.matches("483920", ""));
}
