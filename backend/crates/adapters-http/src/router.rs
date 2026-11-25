//! Rotas HTTP: health e OpenAPI de um lado; acesso, sessão e progresso do outro.

use std::sync::Arc;

use application::modules::health::GetHealth;
use axum::{
    Router,
    extract::DefaultBodyLimit,
    middleware::from_fn_with_state,
    routing::{delete, get, post, put},
};

use crate::modules::account::{
    deactivate_account, download_data_export, get_deletion_options, reactivate_account,
    request_data_export, schedule_account_deletion,
};
use crate::modules::auth::{
    accept_terms, access_request, logout, logout_all, require_session, session_info, signup, verify,
};
use crate::modules::badges::list_badges;
use crate::modules::health::health;
use crate::modules::notifications::{list_notifications, mark_notification_read};
use crate::modules::privacy::{get_public_author, preview_display, set_display_mode};
use crate::modules::profile::{
    add_crm_registration, add_postgraduate, add_residency, get_profile, list_specialties,
    list_universities, remove_crm_registration, remove_postgraduate, remove_residency,
    update_profile,
};
use crate::modules::progress::{record_attempt, sync_progress};
use crate::modules::staff::{
    approve_verification, confirm_fraud, get_verification_file, get_verification_review,
    list_domain_requests, list_verification_queue, reject_verification, revoke_verification,
};
use crate::modules::verification::{
    confirm_institutional_code, list_verifications, request_institutional_code, submit_verification,
};
use crate::openapi::openapi;
use crate::{AccountApi, AuthApi, StaffApi};

/// Comprovante de até 5 MB mais a folga dos demais campos do formulário.
const MAX_UPLOAD_REQUEST_BYTES: usize = 5 * 1024 * 1024 + 64 * 1024;

pub fn router(use_case: Arc<GetHealth>) -> Router {
    Router::new()
        .route("/api/health", get(health))
        .route("/api-docs/openapi.json", get(openapi))
        .with_state(use_case)
}

/// Rotas de `/api/auth/*` e `/api/progress/*`. O `bootstrap` as junta ao router de health.
pub fn auth_router(api: Arc<AuthApi>) -> Router {
    let protected = Router::new()
        .route("/api/auth/session", get(session_info))
        .route("/api/auth/terms", post(accept_terms))
        .route("/api/auth/logout", post(logout))
        .route("/api/auth/logout-all", post(logout_all))
        .route("/api/progress/sync", post(sync_progress))
        .route("/api/progress/attempts", post(record_attempt))
        .layer(from_fn_with_state(api.sessions.clone(), require_session));
    Router::new()
        .route("/api/auth/access-requests", post(access_request))
        .route("/api/auth/verify", post(verify))
        .route("/api/auth/signup", post(signup))
        .merge(protected)
        .with_state(api)
}

/// Rotas da área da conta (`/api/profile/*`, `/api/reference/*`, `/api/badges`); todas exigem sessão.
pub fn account_router(api: Arc<AccountApi>) -> Router {
    Router::new()
        .route("/api/profile", get(get_profile).put(update_profile))
        .route("/api/profile/crm-registrations", post(add_crm_registration))
        .route(
            "/api/profile/crm-registrations/{id}",
            delete(remove_crm_registration),
        )
        .route("/api/profile/residencies", post(add_residency))
        .route("/api/profile/residencies/{id}", delete(remove_residency))
        .route("/api/profile/postgraduates", post(add_postgraduate))
        .route(
            "/api/profile/postgraduates/{id}",
            delete(remove_postgraduate),
        )
        .route("/api/reference/universities", get(list_universities))
        .route("/api/reference/specialties", get(list_specialties))
        .route("/api/badges", get(list_badges))
        .route("/api/privacy/preview", get(preview_display))
        .route("/api/privacy/display-mode", put(set_display_mode))
        .route("/api/account/deactivate", post(deactivate_account))
        .route("/api/account/reactivate", post(reactivate_account))
        .route("/api/account/deletion", post(schedule_account_deletion))
        .route("/api/account/deletion-options", get(get_deletion_options))
        .route("/api/account/exports", post(request_data_export))
        .route(
            "/api/account/exports/{id}/download",
            get(download_data_export),
        )
        .route("/api/notifications", get(list_notifications))
        .route("/api/notifications/{id}/read", post(mark_notification_read))
        .route(
            "/api/verifications",
            get(list_verifications)
                .post(submit_verification)
                .layer(DefaultBodyLimit::max(MAX_UPLOAD_REQUEST_BYTES)),
        )
        .route(
            "/api/verifications/institutional-email",
            post(request_institutional_code),
        )
        .route(
            "/api/verifications/institutional-email/confirm",
            post(confirm_institutional_code),
        )
        .layer(from_fn_with_state(api.sessions.clone(), require_session))
        .with_state(api)
}

/// Página pública do autor: a única rota da conta que não exige sessão.
pub fn public_router(api: Arc<AccountApi>) -> Router {
    Router::new()
        .route("/api/authors/{public_id}", get(get_public_author))
        .with_state(api)
}

/// Rotas da equipe (`/api/staff/*`); exigem sessão e o papel de equipe, checado nos casos de uso.
pub fn staff_router(api: Arc<StaffApi>) -> Router {
    Router::new()
        .route("/api/staff/verifications", get(list_verification_queue))
        .route(
            "/api/staff/verifications/{id}",
            get(get_verification_review),
        )
        .route(
            "/api/staff/verifications/{id}/file",
            get(get_verification_file),
        )
        .route(
            "/api/staff/verifications/{id}/approve",
            post(approve_verification),
        )
        .route(
            "/api/staff/verifications/{id}/reject",
            post(reject_verification),
        )
        .route(
            "/api/staff/verifications/{id}/revoke",
            post(revoke_verification),
        )
        .route("/api/staff/users/{user_id}/fraud", post(confirm_fraud))
        .route("/api/staff/domain-requests", get(list_domain_requests))
        .layer(from_fn_with_state(api.sessions.clone(), require_session))
        .with_state(api)
}

#[cfg(test)]
#[path = "__tests__/router.test.rs"]
mod tests;
