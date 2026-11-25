use crate::test_support::{COOKIE, NOW, Ports, body_of, record, send, versions};

use axum::{
    Router,
    http::{Method, StatusCode, header},
};

use domain::modules::auth::SessionId;

use time::Duration;

use uuid::Uuid;

fn app(ports: Ports) -> Router {
    crate::auth_router(ports.api())
}

#[tokio::test]
async fn ac_20_br_10_session_without_cookie_is_401() {
    let response = send(
        app(Ports::new()),
        Method::GET,
        "/api/auth/session",
        None,
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        response.headers().get(header::CONTENT_TYPE).unwrap(),
        "application/problem+json"
    );
    assert_eq!(body_of(response).await["title"], "Unauthenticated");
}

#[tokio::test]
async fn ac_22_br_11_expired_session_is_401() {
    let mut ports = Ports::new();
    ports
        .sessions
        .expect_find_active()
        .returning(|_, _| Ok(None));

    let response = send(
        app(ports),
        Method::GET,
        "/api/auth/session",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn ac_20_br_10_garbage_cookie_is_401_not_500() {
    for cookie in [
        "session=%%%lixo%%%",
        "session",
        "session=",
        "outro=1",
        ";;;===",
    ] {
        let mut ports = Ports::new();
        ports
            .sessions
            .expect_find_active()
            .returning(|_, _| Ok(None));

        let response = send(
            app(ports),
            Method::GET,
            "/api/auth/session",
            Some(cookie),
            None,
        )
        .await;

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{cookie}");
    }
}

#[tokio::test]
async fn ac_21_br_11_authenticated_request_renews_the_session() {
    let mut ports = Ports::new();
    ports
        .sessions
        .expect_find_active()
        .returning(|_, _| Ok(Some(record())));
    ports
        .sessions
        .expect_touch()
        .withf(|id, used, expires| {
            *id == SessionId(Uuid::from_u128(2))
                && *used == NOW
                && *expires == NOW + Duration::days(30)
        })
        .times(1)
        .returning(|_, _, _| Ok(()));
    ports
        .users
        .expect_latest_accepted()
        .returning(|_| Ok(Some(versions("2", "2"))));
    ports.sessions.expect_revoke().returning(|_, _| Ok(()));

    let response = send(
        app(ports),
        Method::POST,
        "/api/auth/logout",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn ac_20_br_10_the_middleware_needs_only_the_session_service() {
    use axum::{middleware::from_fn_with_state, routing::get};
    let sessions = Ports::new().api().sessions.clone();
    let app = Router::new()
        .route("/probe", get(|| async { "ok" }))
        .layer(from_fn_with_state(
            sessions,
            crate::modules::auth::require_session,
        ));

    let response = send(app, Method::GET, "/probe", None, None).await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
