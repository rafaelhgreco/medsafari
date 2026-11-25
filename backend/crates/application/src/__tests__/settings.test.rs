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

#[test]
fn br_26_br_37_br_41_account_settings_match_the_spec() {
    let settings = AuthSettings::default();

    assert_eq!(settings.institutional_code_valid_minutes, 15);
    assert_eq!(settings.institutional_max_attempts, 5);
    assert_eq!(settings.queue_sla_business_days, 7);
    assert_eq!(settings.deletion_grace_days, 30);
    assert_eq!(settings.export_link_days, 7);
    assert_eq!(settings.export_interval_hours, 24);
    assert_eq!(settings.evidence_retention_days, 90);
    assert_eq!(settings.badge_warning_days, 30);
}
