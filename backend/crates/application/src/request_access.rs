//! Pedido de acesso por e-mail: valida, aplica limites, grava hashes e envia link e código.

use std::sync::Arc;

use domain::Email;
use time::{Duration, OffsetDateTime};

use crate::{
    AuthSettings, Clock, EmailSender, IdGenerator, LoginRequestRepository, NewLoginRequest,
    PortError, SecretGenerator, TokenHasher,
};

#[derive(Debug, thiserror::Error)]
pub enum RequestAccessError {
    #[error("invalid email")]
    InvalidEmail,
    #[error(transparent)]
    Infra(#[from] PortError),
}

pub struct RequestAccess {
    requests: Arc<dyn LoginRequestRepository>,
    secrets: Arc<dyn SecretGenerator>,
    hasher: Arc<dyn TokenHasher>,
    ids: Arc<dyn IdGenerator>,
    email: Arc<dyn EmailSender>,
    clock: Arc<dyn Clock>,
    settings: AuthSettings,
}

/// Texto que vira o hash do código: amarra o código ao e-mail do pedido.
pub(crate) fn code_hash_input(email: &Email, code: &str) -> String {
    format!("{}:{code}", email.as_str())
}

impl RequestAccess {
    pub fn new(
        requests: Arc<dyn LoginRequestRepository>,
        secrets: Arc<dyn SecretGenerator>,
        hasher: Arc<dyn TokenHasher>,
        ids: Arc<dyn IdGenerator>,
        email: Arc<dyn EmailSender>,
        clock: Arc<dyn Clock>,
        settings: AuthSettings,
    ) -> Self {
        Self {
            requests,
            secrets,
            hasher,
            ids,
            email,
            clock,
            settings,
        }
    }

    /// Devolve `Ok(())` tanto quando enviou quanto quando um limite impediu o envio,
    /// para que a resposta não revele nada.
    pub async fn execute(&self, email: &str, ip: &str) -> Result<(), RequestAccessError> {
        let email = Email::parse(email).map_err(|_| RequestAccessError::InvalidEmail)?;
        let now = self.clock.now();
        if self.over_limit(&email, ip, now).await? {
            return Ok(());
        }

        let token = self.secrets.token();
        let code = self.secrets.code();
        self.requests.invalidate_open(&email, now).await?;
        self.requests
            .insert(NewLoginRequest {
                id: self.ids.uuid(),
                email: email.clone(),
                token_hash: self.hasher.hash(&token),
                code_hash: self.hasher.hash(&code_hash_input(&email, code.as_str())),
                ip: ip.to_string(),
                created_at: now,
                expires_at: now + Duration::minutes(i64::from(self.settings.code_valid_minutes)),
            })
            .await?;

        let link = format!(
            "{}{}?token={token}",
            self.settings.app_base_url, self.settings.verify_path
        );
        self.email
            .send_access(&email, &link, &code, self.settings.code_valid_minutes)
            .await?;
        Ok(())
    }

    async fn over_limit(
        &self,
        email: &Email,
        ip: &str,
        now: OffsetDateTime,
    ) -> Result<bool, PortError> {
        let by_email_15min = self
            .requests
            .count_by_email_since(email, now - Duration::minutes(15))
            .await?;
        if by_email_15min >= self.settings.email_per_15min {
            return Ok(true);
        }
        let by_email_day = self
            .requests
            .count_by_email_since(email, now - Duration::days(1))
            .await?;
        if by_email_day >= self.settings.email_per_day {
            return Ok(true);
        }
        let by_ip = self
            .requests
            .count_by_ip_since(ip, now - Duration::hours(1))
            .await?;
        Ok(by_ip >= self.settings.ip_sends_per_hour)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        MockClock, MockEmailSender, MockIdGenerator, MockLoginRequestRepository,
        MockSecretGenerator, MockTokenHasher,
    };
    use domain::AccessCode;
    use mockall::Sequence;
    use time::{Duration, macros::datetime};
    use uuid::Uuid;

    const NOW: OffsetDateTime = datetime!(2026-11-18 12:00:00 UTC);

    struct Mocks {
        requests: MockLoginRequestRepository,
        secrets: MockSecretGenerator,
        hasher: MockTokenHasher,
        ids: MockIdGenerator,
        email: MockEmailSender,
    }

    impl Mocks {
        fn new() -> Self {
            let mut secrets = MockSecretGenerator::new();
            secrets.expect_token().returning(|| "tok".to_string());
            secrets
                .expect_code()
                .returning(|| AccessCode::parse("483920").unwrap());
            let mut hasher = MockTokenHasher::new();
            hasher.expect_hash().returning(|value| format!("h:{value}"));
            let mut ids = MockIdGenerator::new();
            ids.expect_uuid().returning(|| Uuid::from_u128(9));
            Self {
                requests: MockLoginRequestRepository::new(),
                secrets,
                hasher,
                ids,
                email: MockEmailSender::new(),
            }
        }

        /// Nenhum limite atingido.
        fn with_free_counters(mut self) -> Self {
            self.requests
                .expect_count_by_email_since()
                .returning(|_, _| Ok(0));
            self.requests
                .expect_count_by_ip_since()
                .returning(|_, _| Ok(0));
            self
        }

        fn service(self) -> RequestAccess {
            let mut clock = MockClock::new();
            clock.expect_now().returning(|| NOW);
            RequestAccess::new(
                Arc::new(self.requests),
                Arc::new(self.secrets),
                Arc::new(self.hasher),
                Arc::new(self.ids),
                Arc::new(self.email),
                Arc::new(clock),
                AuthSettings::default(),
            )
        }
    }

    #[tokio::test]
    async fn ac_01_br_03_sends_email_with_link_code_and_15_minutes() {
        let mut mocks = Mocks::new().with_free_counters();
        mocks
            .requests
            .expect_invalidate_open()
            .returning(|_, _| Ok(()));
        mocks.requests.expect_insert().returning(|_| Ok(()));
        mocks
            .email
            .expect_send_access()
            .withf(|to, link, code, minutes| {
                to.as_str() == "ana@exemplo.com"
                    && link == "http://localhost:4200/entrar/confirmar?token=tok"
                    && code.as_str() == "483920"
                    && *minutes == 15
            })
            .times(1)
            .returning(|_, _, _, _| Ok(()));

        mocks
            .service()
            .execute("ana@exemplo.com", "1.2.3.4")
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn ac_01_br_02_stores_only_hashes_of_token_and_code() {
        let mut mocks = Mocks::new().with_free_counters();
        mocks
            .requests
            .expect_invalidate_open()
            .returning(|_, _| Ok(()));
        mocks
            .requests
            .expect_insert()
            .withf(|request| {
                request.token_hash == "h:tok"
                    && request.code_hash == "h:ana@exemplo.com:483920"
                    && request.ip == "1.2.3.4"
                    && request.created_at == NOW
                    && request.expires_at == NOW + Duration::minutes(15)
                    && request.id == Uuid::from_u128(9)
            })
            .times(1)
            .returning(|_| Ok(()));
        mocks
            .email
            .expect_send_access()
            .returning(|_, _, _, _| Ok(()));

        mocks
            .service()
            .execute("ana@exemplo.com", "1.2.3.4")
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn ac_03_br_05_normalizes_email_before_counting_and_storing() {
        let mut mocks = Mocks::new();
        mocks
            .requests
            .expect_count_by_email_since()
            .withf(|email, _| email.as_str() == "ana@exemplo.com")
            .returning(|_, _| Ok(0));
        mocks
            .requests
            .expect_count_by_ip_since()
            .returning(|_, _| Ok(0));
        mocks
            .requests
            .expect_invalidate_open()
            .withf(|email, _| email.as_str() == "ana@exemplo.com")
            .returning(|_, _| Ok(()));
        mocks
            .requests
            .expect_insert()
            .withf(|request| request.email.as_str() == "ana@exemplo.com")
            .returning(|_| Ok(()));
        mocks
            .email
            .expect_send_access()
            .withf(|to, _, _, _| to.as_str() == "ana@exemplo.com")
            .returning(|_, _, _, _| Ok(()));

        mocks
            .service()
            .execute("  Ana@Exemplo.com  ", "1.2.3.4")
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn ac_04_br_24_invalid_email_is_rejected_without_sending() {
        let mocks = Mocks::new();

        let result = mocks.service().execute("nao-e-email", "1.2.3.4").await;

        assert!(matches!(result, Err(RequestAccessError::InvalidEmail)));
    }

    #[tokio::test]
    async fn ac_05_br_08_invalidates_open_requests_before_inserting() {
        let mut mocks = Mocks::new().with_free_counters();
        let mut order = Sequence::new();
        mocks
            .requests
            .expect_invalidate_open()
            .withf(|_, now| *now == NOW)
            .times(1)
            .in_sequence(&mut order)
            .returning(|_, _| Ok(()));
        mocks
            .requests
            .expect_insert()
            .times(1)
            .in_sequence(&mut order)
            .returning(|_| Ok(()));
        mocks
            .email
            .expect_send_access()
            .returning(|_, _, _, _| Ok(()));

        mocks
            .service()
            .execute("ana@exemplo.com", "1.2.3.4")
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn ac_06_br_09_fourth_request_in_15_minutes_is_silent_ok() {
        let mut mocks = Mocks::new();
        mocks
            .requests
            .expect_count_by_email_since()
            .withf(|_, since| *since == NOW - Duration::minutes(15))
            .returning(|_, _| Ok(3));
        mocks
            .requests
            .expect_count_by_ip_since()
            .returning(|_, _| Ok(0));

        let result = mocks.service().execute("ana@exemplo.com", "1.2.3.4").await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn ac_06_br_09_eleventh_request_in_a_day_is_silent_ok() {
        let mut mocks = Mocks::new();
        mocks
            .requests
            .expect_count_by_email_since()
            .returning(|_, since| {
                Ok(if since == NOW - Duration::days(1) {
                    10
                } else {
                    0
                })
            });
        mocks
            .requests
            .expect_count_by_ip_since()
            .returning(|_, _| Ok(0));

        let result = mocks.service().execute("ana@exemplo.com", "1.2.3.4").await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn ac_07_br_09_twenty_first_request_from_ip_is_silent_ok() {
        let mut mocks = Mocks::new();
        mocks
            .requests
            .expect_count_by_email_since()
            .returning(|_, _| Ok(0));
        mocks
            .requests
            .expect_count_by_ip_since()
            .withf(|ip, since| ip == "1.2.3.4" && *since == NOW - Duration::hours(1))
            .returning(|_, _| Ok(20));

        let result = mocks.service().execute("ana@exemplo.com", "1.2.3.4").await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn ac_02_br_04_result_is_ok_for_sent_and_for_rate_limited() {
        let mut sent = Mocks::new().with_free_counters();
        sent.requests
            .expect_invalidate_open()
            .returning(|_, _| Ok(()));
        sent.requests.expect_insert().returning(|_| Ok(()));
        sent.email
            .expect_send_access()
            .returning(|_, _, _, _| Ok(()));
        let mut limited = Mocks::new();
        limited
            .requests
            .expect_count_by_email_since()
            .returning(|_, _| Ok(3));
        limited
            .requests
            .expect_count_by_ip_since()
            .returning(|_, _| Ok(0));

        let sent = sent.service().execute("ana@exemplo.com", "1.2.3.4").await;
        let limited = limited
            .service()
            .execute("ana@exemplo.com", "1.2.3.4")
            .await;

        assert!(matches!((sent, limited), (Ok(()), Ok(()))));
    }
}
