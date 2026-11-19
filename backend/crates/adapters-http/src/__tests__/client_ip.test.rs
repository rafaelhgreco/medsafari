use super::*;
use axum::http::{HeaderMap, HeaderValue};

fn headers(name: &'static str, value: &str) -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(name, HeaderValue::from_str(value).unwrap());
    headers
}

fn socket() -> Option<SocketAddr> {
    Some("10.0.0.7:5000".parse().unwrap())
}

#[test]
fn ac_07_br_09_trusted_header_is_used_when_configured() {
    let map = headers("x-forwarded-for", "203.0.113.9, 10.0.0.1");

    let ip = resolve(Some("x-forwarded-for"), &map, socket());

    assert_eq!(ip, "203.0.113.9");
}

#[test]
fn ac_07_br_09_header_is_ignored_when_not_configured() {
    let map = headers("x-forwarded-for", "203.0.113.9");

    assert_eq!(resolve(None, &map, socket()), "10.0.0.7");
}

#[test]
fn ac_07_br_09_falls_back_to_socket_when_header_is_missing_or_blank() {
    assert_eq!(
        resolve(Some("x-forwarded-for"), &HeaderMap::new(), socket()),
        "10.0.0.7"
    );
    let blank = headers("x-forwarded-for", "  ");
    assert_eq!(
        resolve(Some("x-forwarded-for"), &blank, socket()),
        "10.0.0.7"
    );
}

#[test]
fn ac_07_br_09_unknown_when_nothing_identifies_the_client() {
    assert_eq!(resolve(None, &HeaderMap::new(), None), "unknown");
}
