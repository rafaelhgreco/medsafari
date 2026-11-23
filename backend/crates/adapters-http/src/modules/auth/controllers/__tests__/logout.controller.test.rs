use crate::test_support::{COOKIE, NOW, Ports, authed, record, send, versions};

use axum::{
    Router,
    http::{Method, StatusCode, header},
};

use domain::modules::auth::SessionId;

use std::sync::atomic::{AtomicUsize, Ordering};

use uuid::Uuid;

fn app(ports: Ports) -> Router {
    crate::auth_router(ports.api())
}

#[tokio::test]
async fn ac_24_br_12_logout_clears_cookie_and_returns_204() {
    let mut ports = authed(Some(versions("2", "2")));
    ports
        .sessions
        .expect_revoke()
        .withf(|id, now| *id == SessionId(Uuid::from_u128(2)) && *now == NOW)
        .times(1)
        .returning(|_, _| Ok(()));

    let response = send(
        app(ports),
        Method::POST,
        "/api/auth/logout",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let cookie = response
        .headers()
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap();
    assert!(cookie.starts_with("session=;"));
    assert!(cookie.contains("Max-Age=0"));
}

#[tokio::test]
async fn ac_24_br_12_second_logout_with_same_cookie_is_401() {
    let calls = AtomicUsize::new(0);
    let mut ports = Ports::new();
    ports
        .sessions
        .expect_find_active()
        .returning(move |_, _| Ok((calls.fetch_add(1, Ordering::SeqCst) == 0).then(record)));
    ports.sessions.expect_touch().returning(|_, _, _| Ok(()));
    ports
        .users
        .expect_latest_accepted()
        .returning(|_| Ok(Some(versions("2", "2"))));
    ports
        .sessions
        .expect_revoke()
        .times(1)
        .returning(|_, _| Ok(()));
    let router = app(ports);

    let first = send(
        router.clone(),
        Method::POST,
        "/api/auth/logout",
        Some(COOKIE),
        None,
    )
    .await;
    let second = send(router, Method::POST, "/api/auth/logout", Some(COOKIE), None).await;

    assert_eq!(first.status(), StatusCode::NO_CONTENT);
    assert_eq!(second.status(), StatusCode::UNAUTHORIZED);
}
