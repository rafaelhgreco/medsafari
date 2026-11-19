//! Cookie de sessão: `HttpOnly`, `Secure`, `SameSite=Lax`, `Path=/`.

use axum::http::{HeaderMap, HeaderValue, header};
use time::{OffsetDateTime, UtcOffset, macros::format_description};

const NAME: &str = "session";
const ATTRIBUTES: &str = "HttpOnly; Secure; SameSite=Lax; Path=/";

/// Cookie com o token da sessão, válido até `expires_at`.
pub fn set(token: &str, expires_at: OffsetDateTime) -> HeaderValue {
    let format = format_description!(
        "[weekday repr:short], [day] [month repr:short] [year] [hour]:[minute]:[second] GMT"
    );
    let Ok(expires) = expires_at.to_offset(UtcOffset::UTC).format(&format) else {
        return clear();
    };
    HeaderValue::from_str(&format!("{NAME}={token}; {ATTRIBUTES}; Expires={expires}"))
        .unwrap_or_else(|_| clear())
}

/// Cookie que apaga a sessão no navegador.
pub fn clear() -> HeaderValue {
    HeaderValue::from_static(
        "session=; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age=0; Expires=Thu, 01 Jan 1970 00:00:00 GMT",
    )
}

/// Valor do cookie de sessão; ausente, vazio ou malformado vira `None`.
pub fn read(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|line| line.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, value)| *name == NAME && !value.is_empty())
        .map(|(_, value)| value.to_string())
}

#[cfg(test)]
#[path = "__tests__/cookie.test.rs"]
mod tests;
