use super::*;

#[test]
fn ac_21_br_16_name_match_ignores_accents_and_case() {
    assert!(PersonNameMatch::matches("JOSE AGUIAR", "José Aguiar"));
    assert!(PersonNameMatch::matches(
        "  Conceição   D'Ávila ",
        "CONCEICAO D'AVILA"
    ));
}

#[test]
fn ac_20_br_16_different_names_do_not_match() {
    assert!(!PersonNameMatch::matches("Ana Souza", "Maria Lima"));
    assert!(!PersonNameMatch::matches("Ana Souza", "Ana Souza Lima"));
}
