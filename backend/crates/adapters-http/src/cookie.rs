//! Cookie de sessão: `HttpOnly`, `Secure`, `SameSite=Lax`, `Path=/`.

// As rotas que usam estas funções chegam nas próximas tarefas; o `allow` sai junto.
#![allow(dead_code)]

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
mod tests {
    use super::*;
    use axum::http::{HeaderMap, HeaderValue, header};
    use time::macros::datetime;

    fn cookies(values: &[&str]) -> HeaderMap {
        let mut headers = HeaderMap::new();
        for value in values {
            headers.append(header::COOKIE, HeaderValue::from_str(value).unwrap());
        }
        headers
    }

    #[test]
    fn ac_20_br_10_set_cookie_has_httponly_secure_samesite_lax() {
        let value = set("abc123", datetime!(2026-12-18 12:00:00 UTC));
        let text = value.to_str().unwrap();

        assert!(text.starts_with("session=abc123;"));
        for attribute in ["HttpOnly", "Secure", "SameSite=Lax", "Path=/"] {
            assert!(text.contains(attribute), "missing {attribute} in {text}");
        }
        assert!(text.contains("Expires=Fri, 18 Dec 2026 12:00:00 GMT"));
    }

    #[test]
    fn ac_20_br_10_clear_cookie_expires_in_the_past() {
        let value = clear();
        let text = value.to_str().unwrap();

        assert!(text.starts_with("session=;"));
        assert!(text.contains("Max-Age=0"));
        assert!(text.contains("Expires=Thu, 01 Jan 1970 00:00:00 GMT"));
        for attribute in ["HttpOnly", "Secure", "SameSite=Lax", "Path=/"] {
            assert!(text.contains(attribute), "missing {attribute} in {text}");
        }
    }

    #[test]
    fn ac_20_br_10_read_cookie_returns_the_session_value() {
        assert_eq!(
            read(&cookies(&["session=abc; other=1"])).as_deref(),
            Some("abc")
        );
        assert_eq!(
            read(&cookies(&["other=1; session=xyz"])).as_deref(),
            Some("xyz")
        );
        assert_eq!(
            read(&cookies(&["other=1", "session=second"])).as_deref(),
            Some("second")
        );
    }

    #[test]
    fn ac_20_br_10_read_cookie_ignores_empty_and_garbage() {
        assert_eq!(read(&HeaderMap::new()), None);
        assert_eq!(read(&cookies(&["other=1"])), None);
        assert_eq!(read(&cookies(&["session="])), None);
        assert_eq!(read(&cookies(&["session"])), None);
        assert_eq!(read(&cookies(&[";;; =="])), None);
        assert_eq!(read(&cookies(&["xsession=abc"])), None);
    }
}
