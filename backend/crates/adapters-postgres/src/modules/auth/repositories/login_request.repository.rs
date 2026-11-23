use application::modules::auth::{
    CodeOutcome, ConsumeOutcome, LoginRequestRepository, NewLoginRequest,
};
use application::shared::PortError;
use async_trait::async_trait;
use domain::modules::auth::Email;
use time::OffsetDateTime;

use crate::PgStore;
use crate::error::{infra, to_u32};

/// Confere o código do pedido aberto mais recente do e-mail numa única instrução.
/// O `FOR UPDATE` serializa tentativas paralelas: o erro é contado e, ao atingir o
/// limite, o pedido é invalidado antes de a próxima tentativa enxergá-lo.
const VERIFY_CODE: &str = "
WITH target AS (
    SELECT id FROM login_requests
    WHERE email = $1 AND used_at IS NULL AND invalidated_at IS NULL AND expires_at > $3
    ORDER BY created_at DESC
    LIMIT 1
    FOR UPDATE
), updated AS (
    UPDATE login_requests lr SET
        used_at = CASE WHEN lr.code_hash = $2 THEN $3 ELSE lr.used_at END,
        code_attempts = CASE WHEN lr.code_hash = $2 THEN lr.code_attempts ELSE lr.code_attempts + 1 END,
        invalidated_at = CASE
            WHEN lr.code_hash <> $2 AND lr.code_attempts + 1 >= $4 THEN $3
            ELSE lr.invalidated_at
        END
    FROM target
    WHERE lr.id = target.id
    RETURNING (lr.code_hash = $2) AS matched, lr.code_attempts
)
SELECT matched, code_attempts FROM updated";

#[async_trait]
impl LoginRequestRepository for PgStore {
    async fn count_by_email_since(
        &self,
        email: &Email,
        since: OffsetDateTime,
    ) -> Result<u32, PortError> {
        let count: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM login_requests WHERE email = $1 AND created_at >= $2",
        )
        .bind(email.as_str())
        .bind(since)
        .fetch_one(self.pool())
        .await
        .map_err(infra)?;
        Ok(to_u32(count))
    }

    async fn count_by_ip_since(&self, ip: &str, since: OffsetDateTime) -> Result<u32, PortError> {
        let count: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM login_requests WHERE requested_ip = $1 AND created_at >= $2",
        )
        .bind(ip)
        .bind(since)
        .fetch_one(self.pool())
        .await
        .map_err(infra)?;
        Ok(to_u32(count))
    }

    async fn invalidate_open(&self, email: &Email, now: OffsetDateTime) -> Result<(), PortError> {
        sqlx::query(
            "UPDATE login_requests SET invalidated_at = $2
             WHERE email = $1 AND used_at IS NULL AND invalidated_at IS NULL",
        )
        .bind(email.as_str())
        .bind(now)
        .execute(self.pool())
        .await
        .map_err(infra)?;
        Ok(())
    }

    async fn insert(&self, request: NewLoginRequest) -> Result<(), PortError> {
        sqlx::query(
            "INSERT INTO login_requests
                (id, email, token_hash, code_hash, requested_ip, created_at, expires_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(request.id)
        .bind(request.email.as_str())
        .bind(&request.token_hash)
        .bind(&request.code_hash)
        .bind(&request.ip)
        .bind(request.created_at)
        .bind(request.expires_at)
        .execute(self.pool())
        .await
        .map_err(infra)?;
        Ok(())
    }

    async fn consume_by_token(
        &self,
        token_hash: &str,
        now: OffsetDateTime,
    ) -> Result<ConsumeOutcome, PortError> {
        let email: Option<String> = sqlx::query_scalar(
            "UPDATE login_requests SET used_at = $2
             WHERE token_hash = $1 AND used_at IS NULL AND invalidated_at IS NULL AND expires_at > $2
             RETURNING email",
        )
        .bind(token_hash)
        .bind(now)
        .fetch_optional(self.pool())
        .await
        .map_err(infra)?;
        match email {
            None => Ok(ConsumeOutcome::Gone),
            Some(raw) => Email::parse(&raw)
                .map(ConsumeOutcome::Consumed)
                .map_err(|error| PortError::Infra(format!("stored email is invalid: {error}"))),
        }
    }

    async fn verify_code(
        &self,
        email: &Email,
        code_hash: &str,
        now: OffsetDateTime,
        max_attempts: u8,
    ) -> Result<CodeOutcome, PortError> {
        let row: Option<(bool, i32)> = sqlx::query_as(VERIFY_CODE)
            .bind(email.as_str())
            .bind(code_hash)
            .bind(now)
            .bind(i32::from(max_attempts))
            .fetch_optional(self.pool())
            .await
            .map_err(infra)?;
        Ok(match row {
            None => CodeOutcome::Gone,
            Some((true, _)) => CodeOutcome::Consumed,
            Some((false, attempts)) => CodeOutcome::Wrong {
                remaining: u8::try_from((i32::from(max_attempts) - attempts).max(0)).unwrap_or(0),
            },
        })
    }

    async fn count_code_attempts_by_ip_since(
        &self,
        ip: &str,
        since: OffsetDateTime,
    ) -> Result<u32, PortError> {
        let count: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM code_attempt_log WHERE ip = $1 AND attempted_at >= $2",
        )
        .bind(ip)
        .bind(since)
        .fetch_one(self.pool())
        .await
        .map_err(infra)?;
        Ok(to_u32(count))
    }

    async fn log_code_attempt(&self, ip: &str, at: OffsetDateTime) -> Result<(), PortError> {
        sqlx::query("INSERT INTO code_attempt_log (ip, attempted_at) VALUES ($1, $2)")
            .bind(ip)
            .bind(at)
            .execute(self.pool())
            .await
            .map_err(infra)?;
        Ok(())
    }
}
