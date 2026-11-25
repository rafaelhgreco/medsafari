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
    pub institutional_code_valid_minutes: u32,
    pub institutional_max_attempts: u8,
    pub queue_sla_business_days: u32,
    pub deletion_grace_days: i64,
    pub export_link_days: i64,
    pub export_interval_hours: i64,
    pub evidence_retention_days: i64,
    pub badge_warning_days: i64,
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
            institutional_code_valid_minutes: 15,
            institutional_max_attempts: 5,
            queue_sla_business_days: 7,
            deletion_grace_days: 30,
            export_link_days: 7,
            export_interval_hours: 24,
            evidence_retention_days: 90,
            badge_warning_days: 30,
        }
    }
}

#[cfg(test)]
#[path = "__tests__/settings.test.rs"]
mod tests;
