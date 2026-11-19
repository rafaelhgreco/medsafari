//! Sessão atual, aceite de nova versão dos termos e logout.

use std::sync::Arc;

use application::{AcceptedTerms, Principal, SessionError, TermsError};
use axum::{
    Extension, Json, Router,
    extract::State,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::access::TermsDto;
use super::version_mismatch;
use crate::json::ApiJson;
use crate::{ApiError, AuthApi, ClientIp, Problem, cookie};

pub(super) fn routes() -> Router<Arc<AuthApi>> {
    Router::new()
        .route("/api/auth/session", get(session_info))
        .route("/api/auth/terms", post(accept_terms))
        .route("/api/auth/logout", post(logout))
        .route("/api/auth/logout-all", post(logout_all))
}

/// Dados da sessão atual. O identificador interno do usuário nunca aparece aqui.
#[derive(Debug, Serialize, ToSchema)]
pub struct SessionResponse {
    pub email: String,
    pub display_name: Option<String>,
    pub terms_pending: bool,
    pub current_terms: TermsDto,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AcceptTermsBody {
    pub accepted: TermsDto,
}

fn session_error(error: SessionError) -> ApiError {
    match error {
        SessionError::Unauthenticated => super::middleware::unauthenticated(),
        SessionError::Infra(_) => ApiError::Internal,
    }
}

/// Informa o usuário da sessão e se há termos novos a aceitar.
#[utoipa::path(
    get,
    path = "/api/auth/session",
    security(("session" = [])),
    responses(
        (status = 200, description = "Current session", body = SessionResponse),
        (status = 401, description = "No valid session", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn session_info(
    State(api): State<Arc<AuthApi>>,
    Extension(principal): Extension<Principal>,
) -> Result<Json<SessionResponse>, ApiError> {
    let view = api.sessions.get(&principal).await.map_err(session_error)?;
    Ok(Json(SessionResponse {
        email: view.email.as_str().to_string(),
        display_name: view.display_name,
        terms_pending: view.terms_pending,
        current_terms: TermsDto {
            termos: view.current_terms.termos.as_str().to_string(),
            privacidade: view.current_terms.privacidade.as_str().to_string(),
        },
    }))
}

/// Aceita a versão vigente dos termos. Permitido mesmo com termos pendentes.
#[utoipa::path(
    post,
    path = "/api/auth/terms",
    request_body = AcceptTermsBody,
    security(("session" = [])),
    responses(
        (status = 204, description = "Terms accepted"),
        (status = 401, description = "No valid session", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Version mismatch", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn accept_terms(
    State(api): State<Arc<AuthApi>>,
    Extension(principal): Extension<Principal>,
    ClientIp(ip): ClientIp,
    ApiJson(body): ApiJson<AcceptTermsBody>,
) -> Result<StatusCode, ApiError> {
    api.accept_terms
        .execute(
            &principal,
            AcceptedTerms {
                termos: body.accepted.termos,
                privacidade: body.accepted.privacidade,
            },
            &ip,
        )
        .await
        .map_err(|error| match error {
            TermsError::VersionMismatch => version_mismatch(),
            TermsError::Infra(_) => ApiError::Internal,
        })?;
    Ok(StatusCode::NO_CONTENT)
}

/// Encerra a sessão deste dispositivo.
#[utoipa::path(
    post,
    path = "/api/auth/logout",
    security(("session" = [])),
    responses(
        (status = 204, description = "Session ended; cookie cleared"),
        (status = 401, description = "No valid session", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn logout(
    State(api): State<Arc<AuthApi>>,
    Extension(principal): Extension<Principal>,
) -> Result<Response, ApiError> {
    api.sessions
        .logout(&principal)
        .await
        .map_err(session_error)?;
    Ok((
        StatusCode::NO_CONTENT,
        [(header::SET_COOKIE, cookie::clear())],
    )
        .into_response())
}

/// Encerra todas as sessões da conta.
#[utoipa::path(
    post,
    path = "/api/auth/logout-all",
    security(("session" = [])),
    responses(
        (status = 204, description = "All sessions ended; cookie cleared"),
        (status = 401, description = "No valid session", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn logout_all(
    State(api): State<Arc<AuthApi>>,
    Extension(principal): Extension<Principal>,
) -> Result<Response, ApiError> {
    api.sessions
        .logout_all(&principal)
        .await
        .map_err(session_error)?;
    Ok((
        StatusCode::NO_CONTENT,
        [(header::SET_COOKIE, cookie::clear())],
    )
        .into_response())
}

#[cfg(test)]
mod tests {
    use crate::test_support::{NOW, Ports, versions};
    use application::{SessionRecord, TermsVersions, User};
    use axum::{
        Router,
        body::Body,
        http::{Method, Request, Response, StatusCode, header},
    };
    use domain::{Email, SessionId, UserId};
    use http_body_util::BodyExt;
    use serde_json::{Value, json};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use time::Duration;
    use tower::ServiceExt;
    use uuid::Uuid;

    fn app(ports: Ports) -> Router {
        crate::auth_router(ports.api())
    }

    async fn send(
        app: Router,
        method: Method,
        uri: &str,
        cookie: Option<&str>,
        body: Option<Value>,
    ) -> Response<Body> {
        let mut builder = Request::builder().method(method).uri(uri);
        if let Some(cookie) = cookie {
            builder = builder.header(header::COOKIE, cookie);
        }
        let request = match body {
            Some(body) => builder
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string())),
            None => builder.body(Body::empty()),
        };
        app.oneshot(request.unwrap()).await.unwrap()
    }

    async fn body_of(response: Response<Body>) -> Value {
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        serde_json::from_slice(&bytes).unwrap()
    }

    fn record() -> SessionRecord {
        SessionRecord {
            id: SessionId(Uuid::from_u128(2)),
            user_id: UserId(Uuid::from_u128(1)),
            created_at: NOW - Duration::days(1),
            expires_at: NOW + Duration::days(29),
        }
    }

    /// Sessão válida; `accepted` define se há termos pendentes.
    fn authed(accepted: Option<TermsVersions>) -> Ports {
        let mut ports = Ports::new();
        ports
            .sessions
            .expect_find_active()
            .withf(|hash, now| hash == "h:tok" && *now == NOW)
            .returning(|_, _| Ok(Some(record())));
        ports.sessions.expect_touch().returning(|_, _, _| Ok(()));
        ports
            .users
            .expect_latest_accepted()
            .returning(move |_| Ok(accepted.clone()));
        ports
    }

    const COOKIE: &str = "session=tok";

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
    async fn ac_21_br_11_session_response_has_no_user_id() {
        let mut ports = authed(Some(versions("2", "2")));
        ports.users.expect_find_by_id().returning(|id| {
            Ok(Some(User {
                id,
                email: Email::parse("ana@exemplo.com").unwrap(),
                display_name: Some("Ana".to_string()),
            }))
        });

        let response = send(
            app(ports),
            Method::GET,
            "/api/auth/session",
            Some(COOKIE),
            None,
        )
        .await;

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            body_of(response).await,
            json!({
                "email": "ana@exemplo.com",
                "display_name": "Ana",
                "terms_pending": false,
                "current_terms": {"termos": "2", "privacidade": "2"}
            })
        );
    }

    #[tokio::test]
    async fn ac_26_br_14_session_reports_terms_pending() {
        let mut ports = authed(Some(versions("1", "1")));
        ports.users.expect_find_by_id().returning(|id| {
            Ok(Some(User {
                id,
                email: Email::parse("ana@exemplo.com").unwrap(),
                display_name: None,
            }))
        });

        let response = send(
            app(ports),
            Method::GET,
            "/api/auth/session",
            Some(COOKIE),
            None,
        )
        .await;

        assert_eq!(response.status(), StatusCode::OK);
        let body = body_of(response).await;
        assert_eq!(body["terms_pending"], true);
        assert_eq!(body["display_name"], Value::Null);
    }

    #[tokio::test]
    async fn ac_27_br_14_accept_terms_returns_204_even_when_terms_are_pending() {
        let mut ports = authed(Some(versions("1", "1")));
        ports
            .users
            .expect_record_acceptances()
            .withf(|id, acceptances| *id == UserId(Uuid::from_u128(1)) && acceptances.len() == 2)
            .times(1)
            .returning(|_, _| Ok(()));

        let response = send(
            app(ports),
            Method::POST,
            "/api/auth/terms",
            Some(COOKIE),
            Some(json!({"accepted": {"termos": "2", "privacidade": "2"}})),
        )
        .await;

        assert_eq!(response.status(), StatusCode::NO_CONTENT);
    }

    #[tokio::test]
    async fn ac_27_br_13_accept_terms_with_old_version_is_422() {
        let ports = authed(Some(versions("1", "1")));

        let response = send(
            app(ports),
            Method::POST,
            "/api/auth/terms",
            Some(COOKIE),
            Some(json!({"accepted": {"termos": "1", "privacidade": "2"}})),
        )
        .await;

        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body_of(response).await["title"], "Terms Version Mismatch");
    }

    #[tokio::test]
    async fn ac_27_br_14_accept_terms_without_session_is_401() {
        let response = send(
            app(Ports::new()),
            Method::POST,
            "/api/auth/terms",
            None,
            Some(json!({"accepted": {"termos": "2", "privacidade": "2"}})),
        )
        .await;

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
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
}
