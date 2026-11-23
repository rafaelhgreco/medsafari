use super::*;

#[test]
fn ac_01_br_06_settings_defaults_match_the_spec() {
    let settings = AuthSettings::default();

    assert_eq!(settings.code_valid_minutes, 15);
    assert_eq!(settings.verify_path, "/entrar/confirmar");
}

#[test]
fn ac_06_br_09_settings_limits_match_the_spec() {
    let settings = AuthSettings::default();

    assert_eq!(settings.email_per_15min, 3);
    assert_eq!(settings.email_per_day, 10);
    assert_eq!(settings.ip_sends_per_hour, 20);
    assert_eq!(settings.ip_code_attempts_per_hour, 30);
    assert_eq!(settings.max_attempts_per_batch, 1000);
}

#[test]
fn ac_12_br_07_settings_max_code_attempts_is_five() {
    assert_eq!(AuthSettings::default().max_code_attempts, 5);
}

#[test]
fn ac_18_br_22_settings_signup_window_is_15_minutes() {
    assert_eq!(AuthSettings::default().signup_valid_minutes, 15);
}
