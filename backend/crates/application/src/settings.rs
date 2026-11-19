/// Validades e limites do módulo de acesso. Os valores seguem a coleta técnica e
/// podem ser ajustados com dados do piloto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthSettings {
    pub code_valid_minutes: u32,
    pub max_code_attempts: u8,
    pub email_per_15min: u32,
    pub email_per_day: u32,
    pub ip_sends_per_hour: u32,
    pub ip_code_attempts_per_hour: u32,
    pub signup_valid_minutes: u32,
    pub max_attempts_per_batch: usize,
    /// Origem do frontend usada para montar o link do e-mail.
    pub app_base_url: String,
    /// Rota do frontend que recebe o token do link.
    pub verify_path: String,
}

impl Default for AuthSettings {
    fn default() -> Self {
        Self {
            code_valid_minutes: 15,
            max_code_attempts: 5,
            email_per_15min: 3,
            email_per_day: 10,
            ip_sends_per_hour: 20,
            ip_code_attempts_per_hour: 30,
            signup_valid_minutes: 15,
            max_attempts_per_batch: 1000,
            app_base_url: "http://localhost:4200".to_string(),
            verify_path: "/entrar/confirmar".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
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
}
