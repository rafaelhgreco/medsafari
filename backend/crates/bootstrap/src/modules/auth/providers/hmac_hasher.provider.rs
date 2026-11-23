use application::modules::auth::TokenHasher;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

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

#[cfg(test)]
#[path = "__tests__/hmac_hasher.provider.test.rs"]
mod tests;
