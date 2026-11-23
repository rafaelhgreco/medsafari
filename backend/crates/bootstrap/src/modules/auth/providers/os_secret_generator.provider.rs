use application::modules::auth::SecretGenerator;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use domain::modules::auth::AccessCode;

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

#[cfg(test)]
#[path = "__tests__/os_secret_generator.provider.test.rs"]
mod tests;
