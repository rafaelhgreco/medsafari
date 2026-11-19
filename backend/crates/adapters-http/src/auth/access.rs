//! Pedido de acesso, confirmação por link ou código e fim do cadastro.

use std::sync::Arc;

use application::{
    AcceptedTerms, Credential, RequestAccessError, SignupError, VerifyError, VerifyOutcome,
};
use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::post,
};
use serde::{Deserialize, Serialize};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use utoipa::ToSchema;

use super::label::label;
use crate::json::ApiJson;
use crate::{ApiError, AuthApi, ClientIp, Problem, cookie};

const ACCESS_MESSAGE: &str =
    "Se este e-mail puder ser usado, enviamos um link e um código. Confira também o spam.";

pub(super) fn routes() -> Router<Arc<AuthApi>> {
    Router::new()
        .route("/api/auth/access-requests", post(access_request))
        .route("/api/auth/verify", post(verify))
        .route("/api/auth/signup", post(signup))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AccessRequestBody {
    pub email: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AcceptedResponse {
    pub message: String,
}

/// Credencial: `{token}` (link) ou `{email, code}` (código de 6 dígitos).
#[derive(Debug, Deserialize, ToSchema)]
pub struct VerifyBody {
    pub token: Option<String>,
    pub email: Option<String>,
    pub code: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct TermsDto {
    pub termos: String,
    pub privacidade: String,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum VerifyResponse {
    Authenticated,
    TermsRequired {
        signup_token: String,
        expires_at: String,
        terms: TermsDto,
    },
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SignupBody {
    pub signup_token: String,
    pub accepted: TermsDto,
    pub display_name: Option<String>,
}

fn user_agent(headers: &HeaderMap) -> String {
    label(
        headers
            .get(header::USER_AGENT)
            .and_then(|value| value.to_str().ok()),
    )
}

fn rfc3339(moment: OffsetDateTime) -> Result<String, ApiError> {
    moment.format(&Rfc3339).map_err(|_| ApiError::Internal)
}

fn invalid_email() -> ApiError {
    ApiError::problem(
        StatusCode::UNPROCESSABLE_ENTITY,
        "Invalid Email Format",
        "The email address is not valid.",
    )
}

fn invalid_code() -> ApiError {
    ApiError::problem(
        StatusCode::UNPROCESSABLE_ENTITY,
        "Invalid Code",
        "The code is not valid.",
    )
}

fn verify_error(error: VerifyError) -> ApiError {
    match error {
        VerifyError::Gone => ApiError::problem(
            StatusCode::GONE,
            "Access Expired Or Used",
            "This access link or code has expired or was already used.",
        ),
        VerifyError::WrongCode { remaining } => invalid_code().with_attempts_remaining(remaining),
        VerifyError::InvalidCode => invalid_code(),
        VerifyError::InvalidEmail => invalid_email(),
        VerifyError::TooManyAttempts => ApiError::problem(
            StatusCode::TOO_MANY_REQUESTS,
            "Too Many Attempts",
            "Too many code attempts. Try again later.",
        ),
        VerifyError::Infra(_) => ApiError::Internal,
    }
}

fn signup_error(error: SignupError) -> ApiError {
    match error {
        SignupError::Gone => ApiError::problem(
            StatusCode::GONE,
            "Signup Expired",
            "The signup confirmation expired or was already used.",
        ),
        SignupError::VersionMismatch => ApiError::problem(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Terms Version Mismatch",
            "The accepted versions are not the current ones.",
        ),
        SignupError::InvalidDisplayName => ApiError::problem(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Invalid Display Name",
            "The display name must have at most 80 characters.",
        ),
        SignupError::Infra(_) => ApiError::Internal,
    }
}

/// Pede um link e um código de acesso por e-mail. A resposta é sempre a mesma.
#[utoipa::path(
    post,
    path = "/api/auth/access-requests",
    request_body = AccessRequestBody,
    responses(
        (status = 202, description = "Request accepted; same answer for any valid email", body = AcceptedResponse),
        (status = 422, description = "Invalid Email Format", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn access_request(
    State(api): State<Arc<AuthApi>>,
    ClientIp(ip): ClientIp,
    ApiJson(body): ApiJson<AccessRequestBody>,
) -> Result<(StatusCode, Json<AcceptedResponse>), ApiError> {
    api.request_access
        .execute(&body.email, &ip)
        .await
        .map_err(|error| match error {
            RequestAccessError::InvalidEmail => invalid_email(),
            RequestAccessError::Infra(_) => ApiError::Internal,
        })?;
    Ok((
        StatusCode::ACCEPTED,
        Json(AcceptedResponse {
            message: ACCESS_MESSAGE.to_string(),
        }),
    ))
}

/// Confirma o acesso pelo link ou pelo código. Cria a sessão ou pede o aceite dos termos.
#[utoipa::path(
    post,
    path = "/api/auth/verify",
    request_body = VerifyBody,
    responses(
        (status = 200, description = "Authenticated (Set-Cookie) or terms required", body = VerifyResponse),
        (status = 410, description = "Access already used or expired", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Invalid code or request; may carry attempts_remaining", body = Problem, content_type = "application/problem+json"),
        (status = 429, description = "Too many code attempts from this address", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn verify(
    State(api): State<Arc<AuthApi>>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    ApiJson(body): ApiJson<VerifyBody>,
) -> Result<Response, ApiError> {
    let credential = match body {
        VerifyBody {
            token: Some(token), ..
        } => Credential::Token(token),
        VerifyBody {
            email: Some(email),
            code: Some(code),
            ..
        } => Credential::Code { email, code },
        _ => {
            return Err(ApiError::problem(
                StatusCode::UNPROCESSABLE_ENTITY,
                "Invalid Request",
                "Send either a token or an email with a code.",
            ));
        }
    };
    let outcome = api
        .verify
        .execute(credential, &ip, &user_agent(&headers))
        .await
        .map_err(verify_error)?;
    match outcome {
        VerifyOutcome::Authenticated(session) => Ok((
            StatusCode::OK,
            [(
                header::SET_COOKIE,
                cookie::set(&session.token, session.expires_at),
            )],
            Json(VerifyResponse::Authenticated),
        )
            .into_response()),
        VerifyOutcome::TermsRequired {
            signup_token,
            expires_at,
            terms,
        } => Ok(Json(VerifyResponse::TermsRequired {
            signup_token,
            expires_at: rfc3339(expires_at)?,
            terms: TermsDto {
                termos: terms.termos.as_str().to_string(),
                privacidade: terms.privacidade.as_str().to_string(),
            },
        })
        .into_response()),
    }
}

/// Conclui o cadastro: aceita os termos vigentes, cria a conta e a sessão.
#[utoipa::path(
    post,
    path = "/api/auth/signup",
    request_body = SignupBody,
    responses(
        (status = 201, description = "Account created; session cookie set", body = VerifyResponse),
        (status = 410, description = "Signup confirmation expired or already used", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Version mismatch or invalid display name", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn signup(
    State(api): State<Arc<AuthApi>>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    ApiJson(body): ApiJson<SignupBody>,
) -> Result<Response, ApiError> {
    let session = api
        .signup
        .execute(
            &body.signup_token,
            AcceptedTerms {
                termos: body.accepted.termos,
                privacidade: body.accepted.privacidade,
            },
            body.display_name.as_deref(),
            &ip,
            &user_agent(&headers),
        )
        .await
        .map_err(signup_error)?;
    Ok((
        StatusCode::CREATED,
        [(
            header::SET_COOKIE,
            cookie::set(&session.token, session.expires_at),
        )],
        Json(VerifyResponse::Authenticated),
    )
        .into_response())
}

#[cfg(test)]
mod tests {
    use crate::test_support::{NOW, Ports};
    use application::{CodeOutcome, ConsumeOutcome, User};
    use axum::{
        Router,
        body::Body,
        http::{Method, Request, Response, StatusCode, header},
    };
    use domain::{Email, UserId};
    use http_body_util::BodyExt;
    use serde_json::{Value, json};
    use time::Duration;
    use tower::ServiceExt;
    use uuid::Uuid;

    fn email() -> Email {
        Email::parse("ana@exemplo.com").unwrap()
    }

    fn user() -> User {
        User {
            id: UserId(Uuid::from_u128(1)),
            email: email(),
            display_name: None,
        }
    }

    fn app(ports: Ports) -> Router {
        crate::auth_router(ports.api())
    }

    async fn post(app: Router, uri: &str, body: Value) -> Response<Body> {
        let request = Request::builder()
            .method(Method::POST)
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .header(
                header::USER_AGENT,
                "Mozilla/5.0 (X11; Linux x86_64; rv:132.0) Gecko/20100101 Firefox/132.0",
            )
            .body(Body::from(body.to_string()))
            .unwrap();
        app.oneshot(request).await.unwrap()
    }

    async fn body_of(response: Response<Body>) -> Value {
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        serde_json::from_slice(&bytes).unwrap()
    }

    fn content_type(response: &Response<Body>) -> String {
        response
            .headers()
            .get(header::CONTENT_TYPE)
            .unwrap()
            .to_str()
            .unwrap()
            .to_string()
    }

    fn sending_ports() -> Ports {
        let mut ports = Ports::new();
        ports
            .requests
            .expect_count_by_email_since()
            .returning(|_, _| Ok(0));
        ports
            .requests
            .expect_count_by_ip_since()
            .returning(|_, _| Ok(0));
        ports
            .requests
            .expect_invalidate_open()
            .returning(|_, _| Ok(()));
        ports.requests.expect_insert().returning(|_| Ok(()));
        ports
            .email
            .expect_send_access()
            .returning(|_, _, _, _| Ok(()));
        ports
    }

    fn limited_ports() -> Ports {
        let mut ports = Ports::new();
        ports
            .requests
            .expect_count_by_email_since()
            .returning(|_, _| Ok(3));
        ports
            .requests
            .expect_count_by_ip_since()
            .returning(|_, _| Ok(0));
        ports
    }

    fn code_ports(outcome: CodeOutcome) -> Ports {
        let mut ports = Ports::new();
        ports
            .requests
            .expect_count_code_attempts_by_ip_since()
            .returning(|_, _| Ok(0));
        ports
            .requests
            .expect_log_code_attempt()
            .returning(|_, _| Ok(()));
        ports
            .requests
            .expect_verify_code()
            .returning(move |_, _, _, _| Ok(outcome.clone()));
        ports
    }

    fn existing_user(mut ports: Ports) -> Ports {
        ports
            .users
            .expect_find_by_email()
            .returning(|_| Ok(Some(user())));
        ports.sessions.expect_insert().returning(|_| Ok(()));
        ports
    }

    #[tokio::test]
    async fn ac_02_br_04_access_response_is_identical_for_sent_and_rate_limited() {
        let sent = post(
            app(sending_ports()),
            "/api/auth/access-requests",
            json!({"email": "ana@exemplo.com"}),
        )
        .await;
        let limited = post(
            app(limited_ports()),
            "/api/auth/access-requests",
            json!({"email": "ana@exemplo.com"}),
        )
        .await;

        assert_eq!(sent.status(), StatusCode::ACCEPTED);
        assert_eq!(limited.status(), sent.status());
        let (sent, limited) = (body_of(sent).await, body_of(limited).await);
        assert_eq!(sent, limited);
        assert!(
            sent["message"]
                .as_str()
                .unwrap()
                .contains("Se este e-mail puder ser usado")
        );
    }

    #[tokio::test]
    async fn ac_04_br_24_invalid_email_is_422_invalid_email_format() {
        let response = post(
            app(Ports::new()),
            "/api/auth/access-requests",
            json!({"email": "nao-e-email"}),
        )
        .await;

        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(content_type(&response), "application/problem+json");
        let body = body_of(response).await;
        assert_eq!(body["title"], "Invalid Email Format");
        assert_eq!(body["status"], 422);
    }

    #[tokio::test]
    async fn ac_08_br_06_verify_token_sets_session_cookie_without_token_in_body() {
        let mut ports = existing_user(Ports::new());
        ports
            .requests
            .expect_consume_by_token()
            .withf(|hash, now| hash == "h:link-token" && *now == NOW)
            .returning(|_, _| Ok(ConsumeOutcome::Consumed(email())));

        let response = post(
            app(ports),
            "/api/auth/verify",
            json!({"token": "link-token"}),
        )
        .await;

        assert_eq!(response.status(), StatusCode::OK);
        let cookie = response
            .headers()
            .get(header::SET_COOKIE)
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        assert!(cookie.starts_with("session=tok;"));
        assert!(cookie.contains("HttpOnly"));
        let body = body_of(response).await;
        assert_eq!(body, json!({"status": "authenticated"}));
    }

    #[tokio::test]
    async fn ac_09_br_06_verify_code_returns_authenticated() {
        let ports = existing_user(code_ports(CodeOutcome::Consumed));

        let response = post(
            app(ports),
            "/api/auth/verify",
            json!({"email": "ana@exemplo.com", "code": "483920"}),
        )
        .await;

        assert_eq!(response.status(), StatusCode::OK);
        assert!(response.headers().contains_key(header::SET_COOKIE));
        assert_eq!(body_of(response).await["status"], "authenticated");
    }

    #[tokio::test]
    async fn ac_15_br_21_verify_for_unknown_email_returns_terms_required() {
        let mut ports = Ports::new();
        ports
            .requests
            .expect_consume_by_token()
            .returning(|_, _| Ok(ConsumeOutcome::Consumed(email())));
        ports.users.expect_find_by_email().returning(|_| Ok(None));
        ports.pending.expect_insert().returning(|_, _, _| Ok(()));

        let response = post(
            app(ports),
            "/api/auth/verify",
            json!({"token": "link-token"}),
        )
        .await;

        assert_eq!(response.status(), StatusCode::OK);
        assert!(!response.headers().contains_key(header::SET_COOKIE));
        let expires = (NOW + Duration::minutes(15))
            .format(&time::format_description::well_known::Rfc3339)
            .unwrap();
        assert_eq!(
            body_of(response).await,
            json!({
                "status": "terms_required",
                "signup_token": "tok",
                "expires_at": expires,
                "terms": {"termos": "2", "privacidade": "2"}
            })
        );
    }

    #[tokio::test]
    async fn ac_10_br_06_used_token_is_410() {
        let mut ports = Ports::new();
        ports
            .requests
            .expect_consume_by_token()
            .returning(|_, _| Ok(ConsumeOutcome::Gone));

        let response = post(app(ports), "/api/auth/verify", json!({"token": "usado"})).await;

        assert_eq!(response.status(), StatusCode::GONE);
        assert_eq!(content_type(&response), "application/problem+json");
    }

    #[tokio::test]
    async fn ac_11_br_06_expired_code_is_410() {
        let response = post(
            app(code_ports(CodeOutcome::Gone)),
            "/api/auth/verify",
            json!({"email": "ana@exemplo.com", "code": "483920"}),
        )
        .await;

        assert_eq!(response.status(), StatusCode::GONE);
    }

    #[tokio::test]
    async fn ac_12_br_07_wrong_code_is_422_with_attempts_remaining() {
        let response = post(
            app(code_ports(CodeOutcome::Wrong { remaining: 3 })),
            "/api/auth/verify",
            json!({"email": "ana@exemplo.com", "code": "000000"}),
        )
        .await;

        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let body = body_of(response).await;
        assert_eq!(body["attempts_remaining"], 3);
    }

    #[tokio::test]
    async fn ac_12_br_07_malformed_code_is_422_without_attempts_remaining() {
        let response = post(
            app(Ports::new()),
            "/api/auth/verify",
            json!({"email": "ana@exemplo.com", "code": "abc"}),
        )
        .await;

        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        assert!(body_of(response).await.get("attempts_remaining").is_none());
    }

    #[tokio::test]
    async fn ac_14_br_09_ip_limit_is_429() {
        let mut ports = Ports::new();
        ports
            .requests
            .expect_count_code_attempts_by_ip_since()
            .returning(|_, _| Ok(30));

        let response = post(
            app(ports),
            "/api/auth/verify",
            json!({"email": "ana@exemplo.com", "code": "483920"}),
        )
        .await;

        assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
    }

    #[tokio::test]
    async fn ac_08_br_06_verify_without_credential_is_422() {
        for body in [
            json!({}),
            json!({"email": "ana@exemplo.com"}),
            json!({"code": "483920"}),
        ] {
            let response = post(app(Ports::new()), "/api/auth/verify", body).await;

            assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        }
    }

    #[tokio::test]
    async fn ac_13_br_20_get_on_verify_route_is_405() {
        for uri in [
            "/api/auth/verify",
            "/api/auth/access-requests",
            "/api/auth/signup",
        ] {
            let request = Request::builder()
                .method(Method::GET)
                .uri(uri)
                .body(Body::empty())
                .unwrap();

            let response = app(Ports::new()).oneshot(request).await.unwrap();

            assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED, "{uri}");
        }
    }

    fn signup_body(termos: &str) -> Value {
        json!({
            "signup_token": "signup-tok",
            "accepted": {"termos": termos, "privacidade": "2"},
            "display_name": "Ana"
        })
    }

    fn signup_ports() -> Ports {
        let mut ports = Ports::new();
        ports
            .pending
            .expect_consume()
            .withf(|hash, _| hash == "h:signup-tok")
            .returning(|_, _| Ok(Some(email())));
        ports
            .users
            .expect_create_with_acceptances()
            .returning(|new_user, _| {
                Ok(User {
                    id: new_user.id,
                    email: new_user.email,
                    display_name: new_user.display_name,
                })
            });
        ports.sessions.expect_insert().returning(|_| Ok(()));
        ports
    }

    #[tokio::test]
    async fn ac_15_br_13_signup_returns_201_and_cookie() {
        let response = post(app(signup_ports()), "/api/auth/signup", signup_body("2")).await;

        assert_eq!(response.status(), StatusCode::CREATED);
        let cookie = response
            .headers()
            .get(header::SET_COOKIE)
            .unwrap()
            .to_str()
            .unwrap();
        assert!(cookie.starts_with("session=tok;"));
    }

    #[tokio::test]
    async fn ac_16_br_22_signup_with_expired_token_is_410() {
        let mut ports = Ports::new();
        ports.pending.expect_consume().returning(|_, _| Ok(None));

        let response = post(app(ports), "/api/auth/signup", signup_body("2")).await;

        assert_eq!(response.status(), StatusCode::GONE);
    }

    #[tokio::test]
    async fn ac_17_br_13_signup_with_old_version_is_422() {
        let response = post(app(Ports::new()), "/api/auth/signup", signup_body("1")).await;

        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body_of(response).await["title"], "Terms Version Mismatch");
    }

    #[tokio::test]
    async fn ac_19_br_13_signup_without_display_name_is_201() {
        let body =
            json!({"signup_token": "signup-tok", "accepted": {"termos": "2", "privacidade": "2"}});

        let response = post(app(signup_ports()), "/api/auth/signup", body).await;

        assert_eq!(response.status(), StatusCode::CREATED);
    }

    #[tokio::test]
    async fn ac_19_br_15_signup_with_81_char_display_name_is_422() {
        let body = json!({
            "signup_token": "signup-tok",
            "accepted": {"termos": "2", "privacidade": "2"},
            "display_name": "a".repeat(81)
        });

        let response = post(app(Ports::new()), "/api/auth/signup", body).await;

        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body_of(response).await["title"], "Invalid Display Name");
    }

    #[tokio::test]
    async fn ac_01_br_04_openapi_lists_auth_access_routes() {
        let app = crate::router(std::sync::Arc::new(application::GetHealth::new(
            std::sync::Arc::new(application::MockVersionProvider::new()),
        )));
        let request = Request::builder()
            .uri("/api-docs/openapi.json")
            .body(Body::empty())
            .unwrap();

        let doc = body_of(app.oneshot(request).await.unwrap()).await;

        for path in [
            "/api/auth/access-requests",
            "/api/auth/verify",
            "/api/auth/signup",
        ] {
            assert!(
                doc["paths"][path]["post"].is_object(),
                "{path} missing from OpenAPI"
            );
        }
    }
}
