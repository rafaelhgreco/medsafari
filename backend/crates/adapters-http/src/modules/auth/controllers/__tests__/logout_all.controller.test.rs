use crate::test_support::{COOKIE, Ports, authed, send, versions};

use axum::{
    Router,
    http::{Method, StatusCode, header},
};

use domain::modules::auth::UserId;

use uuid::Uuid;

fn app(ports: Ports) -> Router {
    crate::auth_router(ports.api())
}

#[tokio::test]
async fn ac_25_br_12_logout_all_returns_204() {
    let mut ports = authed(Some(versions("2", "2")));
    ports
        .sessions
        .expect_revoke_all()
        .withf(|id, _| *id == UserId(Uuid::from_u128(1)))
        .times(1)
        .returning(|_, _| Ok(()));

    let response = send(
        app(ports),
        Method::POST,
        "/api/auth/logout-all",
        Some(COOKIE),
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert!(response.headers().contains_key(header::SET_COOKIE));
}
