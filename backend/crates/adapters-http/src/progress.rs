//! Progresso de estudo: sincronização em lote e registro de tentativa avulsa.
//! Todas as rotas exigem sessão (middleware) e recusam quando há termos pendentes.

use std::sync::Arc;

use application::{Principal, ProgressError, RecordOutcome};
use axum::{Extension, Json, Router, extract::State, http::StatusCode, routing::post};
use domain::{Attempt, AttemptId};
use serde::{Deserialize, Serialize};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::json::ApiJson;
use crate::{ApiError, AuthApi, Problem};

const SCHEMA_VERSION: u32 = 1;

pub(crate) fn routes() -> Router<Arc<AuthApi>> {
    Router::new()
        .route("/api/progress/sync", post(sync_progress))
        .route("/api/progress/attempts", post(record_attempt))
}

/// Uma resposta dada a uma questão, no formato guardado pelo navegador.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AttemptDto {
    pub attempt_id: Uuid,
    pub question_id: String,
    pub selected_option: String,
    pub is_correct: bool,
    /// Momento da resposta, em RFC 3339.
    pub answered_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_id: Option<Uuid>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SyncBody {
    pub schema_version: u32,
    pub device_id: Uuid,
    pub attempts: Vec<AttemptDto>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SyncResponse {
    pub schema_version: u32,
    pub attempts: Vec<AttemptDto>,
}

fn invalid_request(detail: &'static str) -> ApiError {
    ApiError::problem(StatusCode::UNPROCESSABLE_ENTITY, "Invalid Request", detail)
}

fn to_attempt(dto: AttemptDto, device_id: Option<Uuid>) -> Result<Attempt, ApiError> {
    if dto.question_id.trim().is_empty() || dto.selected_option.trim().is_empty() {
        return Err(invalid_request(
            "question_id and selected_option are required.",
        ));
    }
    let answered_at = OffsetDateTime::parse(&dto.answered_at, &Rfc3339)
        .map_err(|_| invalid_request("answered_at must be an RFC 3339 timestamp."))?;
    Ok(Attempt {
        attempt_id: AttemptId(dto.attempt_id),
        question_id: dto.question_id,
        selected_option: dto.selected_option,
        is_correct: dto.is_correct,
        answered_at,
        device_id: device_id.or(dto.device_id),
    })
}

fn to_dto(attempt: Attempt) -> Result<AttemptDto, ApiError> {
    Ok(AttemptDto {
        attempt_id: attempt.attempt_id.0,
        question_id: attempt.question_id,
        selected_option: attempt.selected_option,
        is_correct: attempt.is_correct,
        answered_at: attempt
            .answered_at
            .format(&Rfc3339)
            .map_err(|_| ApiError::Internal)?,
        device_id: None,
    })
}

fn progress_error(error: ProgressError) -> ApiError {
    match error {
        ProgressError::TermsPending => ApiError::problem(
            StatusCode::FORBIDDEN,
            "Terms Pending",
            "Accept the current terms to keep using the account.",
        ),
        ProgressError::TooManyAttempts => ApiError::problem(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Batch Too Large",
            "Send at most 1000 attempts per request.",
        ),
        ProgressError::Infra(_) => ApiError::Internal,
    }
}

/// Grava as tentativas novas (idempotente por `attempt_id`) e devolve o progresso completo.
#[utoipa::path(
    post,
    path = "/api/progress/sync",
    request_body = SyncBody,
    security(("session" = [])),
    responses(
        (status = 200, description = "Full progress of the account", body = SyncResponse),
        (status = 401, description = "No valid session", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "Terms pending", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Invalid body, unsupported schema or batch too large", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn sync_progress(
    State(api): State<Arc<AuthApi>>,
    Extension(principal): Extension<Principal>,
    ApiJson(body): ApiJson<SyncBody>,
) -> Result<Json<SyncResponse>, ApiError> {
    if body.schema_version != SCHEMA_VERSION {
        return Err(ApiError::problem(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Unsupported Schema Version",
            "Only schema_version 1 is supported.",
        ));
    }
    let attempts = body
        .attempts
        .into_iter()
        .map(|dto| to_attempt(dto, Some(body.device_id)))
        .collect::<Result<Vec<_>, _>>()?;
    let all = api
        .sync
        .execute(&principal, attempts)
        .await
        .map_err(progress_error)?;
    Ok(Json(SyncResponse {
        schema_version: SCHEMA_VERSION,
        attempts: all.into_iter().map(to_dto).collect::<Result<_, _>>()?,
    }))
}

/// Registra uma tentativa avulsa do usuário logado.
#[utoipa::path(
    post,
    path = "/api/progress/attempts",
    request_body = AttemptDto,
    security(("session" = [])),
    responses(
        (status = 201, description = "Attempt recorded"),
        (status = 200, description = "Attempt already existed"),
        (status = 401, description = "No valid session", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "Terms pending", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Invalid attempt", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn record_attempt(
    State(api): State<Arc<AuthApi>>,
    Extension(principal): Extension<Principal>,
    ApiJson(body): ApiJson<AttemptDto>,
) -> Result<StatusCode, ApiError> {
    let outcome = api
        .record
        .execute(&principal, to_attempt(body, None)?)
        .await
        .map_err(progress_error)?;
    Ok(match outcome {
        RecordOutcome::Created => StatusCode::CREATED,
        RecordOutcome::AlreadyExisted => StatusCode::OK,
    })
}

#[cfg(test)]
mod tests {
    use crate::test_support::{COOKIE, Ports, authed, body_of, send, versions};
    use axum::{
        Router,
        http::{Method, StatusCode},
    };
    use domain::{Attempt, AttemptId};
    use serde_json::{Value, json};
    use time::macros::datetime;
    use uuid::Uuid;

    const DEVICE: &str = "8f1d2c3e-0000-4000-8000-000000000001";

    fn app(ports: Ports) -> Router {
        crate::auth_router(ports.api())
    }

    fn attempt_json(n: u128) -> Value {
        json!({
            "attempt_id": Uuid::from_u128(n).to_string(),
            "question_id": format!("q-{n}"),
            "selected_option": "C",
            "is_correct": true,
            "answered_at": "2026-11-15T12:34:56Z"
        })
    }

    fn attempt(n: u128) -> Attempt {
        Attempt {
            attempt_id: AttemptId(Uuid::from_u128(n)),
            question_id: format!("q-{n}"),
            selected_option: "C".to_string(),
            is_correct: true,
            answered_at: datetime!(2026-11-15 12:34:56 UTC),
            device_id: None,
        }
    }

    fn sync_body(attempts: Vec<Value>) -> Value {
        json!({"schema_version": 1, "device_id": DEVICE, "attempts": attempts})
    }

    async fn sync(ports: Ports, body: Value) -> axum::http::Response<axum::body::Body> {
        send(
            app(ports),
            Method::POST,
            "/api/progress/sync",
            Some(COOKIE),
            Some(body),
        )
        .await
    }

    fn accepted() -> Option<application::TermsVersions> {
        Some(versions("2", "2"))
    }

    #[tokio::test]
    async fn ac_28_br_16_sync_returns_full_progress() {
        let mut ports = authed(accepted());
        ports
            .attempts
            .expect_insert_many()
            .withf(|_, attempts, _| {
                attempts.len() == 2
                    && attempts
                        .iter()
                        .all(|a| a.device_id == Some(Uuid::parse_str(DEVICE).unwrap()))
            })
            .times(1)
            .returning(|_, _, _| Ok(2));
        ports
            .attempts
            .expect_list()
            .returning(|_| Ok(vec![attempt(1), attempt(2), attempt(3)]));

        let response = sync(ports, sync_body(vec![attempt_json(1), attempt_json(2)])).await;

        assert_eq!(response.status(), StatusCode::OK);
        let body = body_of(response).await;
        assert_eq!(body["schema_version"], 1);
        assert_eq!(body["attempts"].as_array().unwrap().len(), 3);
        assert_eq!(body["attempts"][0], attempt_json(1));
    }

    #[tokio::test]
    async fn ac_29_br_16_sync_repeated_returns_same_total() {
        let mut ports = authed(accepted());
        ports
            .attempts
            .expect_insert_many()
            .returning(|_, _, _| Ok(0));
        ports
            .attempts
            .expect_list()
            .returning(|_| Ok((1..=35).map(attempt).collect()));

        let response = sync(ports, sync_body(vec![attempt_json(31), attempt_json(32)])).await;

        assert_eq!(
            body_of(response).await["attempts"]
                .as_array()
                .unwrap()
                .len(),
            35
        );
    }

    #[tokio::test]
    async fn ac_30_br_17_sync_with_empty_list_returns_account_attempts() {
        let mut ports = authed(accepted());
        ports
            .attempts
            .expect_insert_many()
            .returning(|_, _, _| Ok(0));
        ports
            .attempts
            .expect_list()
            .returning(|_| Ok((1..=30).map(attempt).collect()));

        let response = sync(ports, sync_body(vec![])).await;

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            body_of(response).await["attempts"]
                .as_array()
                .unwrap()
                .len(),
            30
        );
    }

    #[tokio::test]
    async fn ac_28_br_16_sync_over_1000_attempts_is_422() {
        let attempts: Vec<Value> = (1..=1001).map(attempt_json).collect();

        let response = sync(authed(accepted()), sync_body(attempts)).await;

        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body_of(response).await["title"], "Batch Too Large");
    }

    #[tokio::test]
    async fn ac_26_br_14_sync_with_terms_pending_is_403() {
        let ports = authed(Some(versions("1", "1")));

        let response = sync(ports, sync_body(vec![attempt_json(1)])).await;

        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        assert_eq!(body_of(response).await["title"], "Terms Pending");
    }

    #[tokio::test]
    async fn ac_28_br_16_unknown_schema_version_is_422() {
        let body = json!({"schema_version": 2, "device_id": DEVICE, "attempts": []});

        let response = sync(authed(accepted()), body).await;

        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(
            body_of(response).await["title"],
            "Unsupported Schema Version"
        );
    }

    #[tokio::test]
    async fn ac_28_br_16_sync_without_session_is_401() {
        let response = send(
            app(Ports::new()),
            Method::POST,
            "/api/progress/sync",
            None,
            Some(sync_body(vec![])),
        )
        .await;

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn ac_28_br_16_attempt_with_bad_timestamp_or_blank_fields_is_422() {
        let mut bad_time = attempt_json(1);
        bad_time["answered_at"] = json!("ontem de manha");
        let mut blank_question = attempt_json(2);
        blank_question["question_id"] = json!("  ");
        let mut blank_option = attempt_json(3);
        blank_option["selected_option"] = json!("");

        for bad in [bad_time, blank_question, blank_option] {
            let response = sync(authed(accepted()), sync_body(vec![bad])).await;

            assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        }
    }

    #[tokio::test]
    async fn ac_31_br_18_record_new_attempt_is_201() {
        let mut ports = authed(accepted());
        ports
            .attempts
            .expect_insert_one()
            .withf(|_, a, _| {
                a.attempt_id == AttemptId(Uuid::from_u128(7)) && a.question_id == "q-7"
            })
            .times(1)
            .returning(|_, _, _| Ok(true));

        let response = send(
            app(ports),
            Method::POST,
            "/api/progress/attempts",
            Some(COOKIE),
            Some(attempt_json(7)),
        )
        .await;

        assert_eq!(response.status(), StatusCode::CREATED);
    }

    #[tokio::test]
    async fn ac_32_br_18_record_existing_attempt_is_200() {
        let mut ports = authed(accepted());
        ports
            .attempts
            .expect_insert_one()
            .returning(|_, _, _| Ok(false));

        let response = send(
            app(ports),
            Method::POST,
            "/api/progress/attempts",
            Some(COOKIE),
            Some(attempt_json(7)),
        )
        .await;

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn ac_33_br_19_record_accepts_unknown_question_id() {
        let mut ports = authed(accepted());
        ports
            .attempts
            .expect_insert_one()
            .returning(|_, _, _| Ok(true));
        let mut body = attempt_json(8);
        body["question_id"] = json!("questao-que-nao-existe");

        let response = send(
            app(ports),
            Method::POST,
            "/api/progress/attempts",
            Some(COOKIE),
            Some(body),
        )
        .await;

        assert_eq!(response.status(), StatusCode::CREATED);
    }

    #[tokio::test]
    async fn ac_26_br_14_record_with_terms_pending_is_403() {
        let ports = authed(Some(versions("1", "1")));

        let response = send(
            app(ports),
            Method::POST,
            "/api/progress/attempts",
            Some(COOKIE),
            Some(attempt_json(7)),
        )
        .await;

        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn ac_01_br_01_openapi_describes_every_auth_and_progress_route() {
        let app = crate::router(std::sync::Arc::new(application::GetHealth::new(
            std::sync::Arc::new(application::MockVersionProvider::new()),
        )));

        let doc = body_of(send(app, Method::GET, "/api-docs/openapi.json", None, None).await).await;

        let expected = [
            ("/api/health", "get"),
            ("/api/auth/access-requests", "post"),
            ("/api/auth/verify", "post"),
            ("/api/auth/signup", "post"),
            ("/api/auth/session", "get"),
            ("/api/auth/terms", "post"),
            ("/api/auth/logout", "post"),
            ("/api/auth/logout-all", "post"),
            ("/api/progress/sync", "post"),
            ("/api/progress/attempts", "post"),
        ];
        for (path, method) in expected {
            assert!(
                doc["paths"][path][method].is_object(),
                "{method} {path} missing from OpenAPI"
            );
        }
        assert_eq!(
            doc["components"]["securitySchemes"]["session"]["in"],
            "cookie"
        );
        assert!(doc["components"]["schemas"]["SyncBody"].is_object());
        assert!(doc["components"]["schemas"]["SyncResponse"].is_object());
    }
}
