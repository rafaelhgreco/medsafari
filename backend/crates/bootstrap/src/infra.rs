//! Adaptadores de infraestrutura das portas da `application`: relógio, aleatoriedade,
//! HMAC, política de termos e e-mail. Ficam aqui por precedente do `CargoVersion`.

use std::sync::Arc;

use application::{
    Clock, EmailSender, IdGenerator, PortError, SecretGenerator, TermsPolicy, TermsVersions,
    TokenHasher,
};
use async_trait::async_trait;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use domain::{AccessCode, DocumentVersion, DomainError, Email};
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use time::OffsetDateTime;
use uuid::Uuid;

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> OffsetDateTime {
        OffsetDateTime::now_utc()
    }
}

pub struct OsIdGenerator;

impl IdGenerator for OsIdGenerator {
    fn uuid(&self) -> Uuid {
        Uuid::new_v4()
    }
}

fn random_bytes<const N: usize>() -> [u8; N] {
    let mut bytes = [0u8; N];
    // Sem aleatoriedade do sistema não há como gerar segredo seguro: falhar alto é o certo.
    getrandom::fill(&mut bytes).expect("operating system randomness is unavailable");
    bytes
}

/// Token de 32 bytes em base64 url-safe e código de 6 dígitos sem viés de módulo.
pub struct OsSecretGenerator;

impl SecretGenerator for OsSecretGenerator {
    fn token(&self) -> String {
        URL_SAFE_NO_PAD.encode(random_bytes::<32>())
    }

    fn code(&self) -> AccessCode {
        // Maior múltiplo de 1.000.000 abaixo de 2^32: descartar o resto evita viés.
        const LIMIT: u32 = 4_294_000_000;
        loop {
            let value = u32::from_be_bytes(random_bytes::<4>());
            if value < LIMIT {
                let digits = format!("{:06}", value % 1_000_000);
                if let Ok(code) = AccessCode::parse(&digits) {
                    return code;
                }
            }
        }
    }
}

type HmacSha256 = Hmac<Sha256>;

/// HMAC-SHA256 com segredo do servidor; o hash é guardado em hexadecimal.
pub struct HmacHasher {
    mac: HmacSha256,
}

impl HmacHasher {
    pub fn new(secret: &str) -> Self {
        Self {
            // HMAC aceita chave de qualquer tamanho, então `new_from_slice` não falha.
            mac: HmacSha256::new_from_slice(secret.as_bytes())
                .expect("hmac accepts keys of any length"),
        }
    }

    fn digest(&self, value: &str) -> HmacSha256 {
        let mut mac = self.mac.clone();
        mac.update(value.as_bytes());
        mac
    }
}

fn decode_hex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok())
        .collect()
}

impl TokenHasher for HmacHasher {
    fn hash(&self, value: &str) -> String {
        self.digest(value)
            .finalize()
            .into_bytes()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    fn matches(&self, value: &str, hash: &str) -> bool {
        decode_hex(hash).is_some_and(|expected| self.digest(value).verify_slice(&expected).is_ok())
    }
}

/// Versões vigentes dos Termos e da Política, vindas da configuração.
pub struct EnvTermsPolicy {
    current: TermsVersions,
}

impl EnvTermsPolicy {
    pub fn new(termos: &str, privacidade: &str) -> Result<Self, DomainError> {
        Ok(Self {
            current: TermsVersions {
                termos: DocumentVersion::new(termos)?,
                privacidade: DocumentVersion::new(privacidade)?,
            },
        })
    }
}

impl TermsPolicy for EnvTermsPolicy {
    fn current(&self) -> TermsVersions {
        self.current.clone()
    }
}

/// Só para desenvolvimento: registra o link e o código no log em vez de enviar e-mail.
/// É a única exceção à regra de nunca logar segredos de acesso.
pub struct LogEmailSender;

#[async_trait]
impl EmailSender for LogEmailSender {
    async fn send_access(
        &self,
        to: &Email,
        link: &str,
        code: &AccessCode,
        valid_minutes: u32,
    ) -> Result<(), PortError> {
        tracing::info!(
            to = to.as_str(),
            link,
            code = code.as_str(),
            valid_minutes,
            "dev email: access link and code"
        );
        Ok(())
    }
}

/// Envia em segundo plano: a resposta HTTP não espera o provedor nem muda se ele falhar,
/// o que mantém a resposta do pedido de acesso igual para qualquer e-mail.
pub struct BackgroundEmailSender {
    inner: Arc<dyn EmailSender>,
}

impl BackgroundEmailSender {
    pub fn new(inner: Arc<dyn EmailSender>) -> Self {
        Self { inner }
    }
}

#[async_trait]
impl EmailSender for BackgroundEmailSender {
    async fn send_access(
        &self,
        to: &Email,
        link: &str,
        code: &AccessCode,
        valid_minutes: u32,
    ) -> Result<(), PortError> {
        let inner = self.inner.clone();
        let (to, link, code) = (to.clone(), link.to_string(), code.clone());
        tokio::spawn(async move {
            if let Err(error) = inner.send_access(&to, &link, &code, valid_minutes).await {
                tracing::warn!(%error, "access email could not be sent");
            }
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use application::{
        Clock, EmailSender, IdGenerator, MockEmailSender, PortError, SecretGenerator, TermsPolicy,
        TokenHasher,
    };
    use domain::{AccessCode, Email};
    use std::collections::HashSet;
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };
    use std::time::Duration;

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

    #[tokio::test]
    async fn ac_02_br_04_background_sender_returns_even_when_inner_fails() {
        let attempted = Arc::new(AtomicBool::new(false));
        let flag = attempted.clone();
        let mut inner = MockEmailSender::new();
        inner.expect_send_access().returning(move |_, _, _, _| {
            flag.store(true, Ordering::SeqCst);
            Err(PortError::Infra("smtp fora do ar".into()))
        });
        let sender = BackgroundEmailSender::new(Arc::new(inner));

        let result = sender
            .send_access(
                &Email::parse("ana@exemplo.com").unwrap(),
                "http://localhost/x?token=t",
                &AccessCode::parse("483920").unwrap(),
                15,
            )
            .await;

        assert!(result.is_ok());
        tokio::time::timeout(Duration::from_secs(2), async {
            while !attempted.load(Ordering::SeqCst) {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("the inner sender must still be attempted in the background");
    }

    #[test]
    fn ac_06_br_09_secret_generator_code_is_always_six_digits() {
        let secrets = OsSecretGenerator;

        for _ in 0..2000 {
            let code = secrets.code();

            assert_eq!(code.as_str().len(), 6);
            assert!(AccessCode::parse(code.as_str()).is_ok());
        }
    }

    #[test]
    fn ac_20_br_10_secret_generator_tokens_are_unique_and_url_safe() {
        let secrets = OsSecretGenerator;

        let tokens: HashSet<String> = (0..500).map(|_| secrets.token()).collect();

        assert_eq!(tokens.len(), 500);
        for token in &tokens {
            assert_eq!(token.len(), 43);
            assert!(
                token
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            );
        }
    }

    #[test]
    fn ac_15_br_13_terms_policy_returns_configured_versions() {
        let policy = EnvTermsPolicy::new("2", "3").unwrap();

        let current = policy.current();

        assert_eq!(current.termos.as_str(), "2");
        assert_eq!(current.privacidade.as_str(), "3");
        assert!(EnvTermsPolicy::new("  ", "3").is_err());
    }

    #[test]
    fn ac_21_br_11_system_clock_and_id_generator_produce_fresh_values() {
        let before = time::OffsetDateTime::now_utc();
        let now = SystemClock.now();
        let after = time::OffsetDateTime::now_utc();

        assert!(before <= now && now <= after);
        assert_ne!(OsIdGenerator.uuid(), OsIdGenerator.uuid());
    }
}
