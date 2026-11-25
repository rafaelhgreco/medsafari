//! Rotinas agendadas: cada uma roda uma vez e termina, para o cron ou o systemd chamarem.

use std::sync::Arc;

use application::modules::account::{AccountAppError, ExecuteDueDeletions, PurgeExpiredExports};
use application::modules::badges::{
    BadgesAppError, ExpireStudentBadges, WarnExpiringStudentBadges,
};
use application::modules::verification::{PurgeExpiredEvidence, VerificationAppError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Job {
    PurgeEvidence,
    ExecuteDeletions,
    ExpireBadges,
    WarnBadges,
    PurgeExports,
}

impl Job {
    pub const ALL: [Self; 5] = [
        Self::PurgeEvidence,
        Self::ExecuteDeletions,
        Self::ExpireBadges,
        Self::WarnBadges,
        Self::PurgeExports,
    ];

    pub fn parse(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|job| job.name() == raw)
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::PurgeEvidence => "purge-evidence",
            Self::ExecuteDeletions => "execute-deletions",
            Self::ExpireBadges => "expire-badges",
            Self::WarnBadges => "warn-badges",
            Self::PurgeExports => "purge-exports",
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum JobError {
    #[error(transparent)]
    Verification(#[from] VerificationAppError),
    #[error(transparent)]
    Account(#[from] AccountAppError),
    #[error(transparent)]
    Badges(#[from] BadgesAppError),
}

/// Casos de uso das rotinas; cada rotina é idempotente e devolve quantos itens tratou.
pub struct JobRunner {
    purge_evidence: Arc<PurgeExpiredEvidence>,
    execute_deletions: Arc<ExecuteDueDeletions>,
    expire_badges: Arc<ExpireStudentBadges>,
    warn_badges: Arc<WarnExpiringStudentBadges>,
    purge_exports: Arc<PurgeExpiredExports>,
}

impl JobRunner {
    pub fn new(
        purge_evidence: Arc<PurgeExpiredEvidence>,
        execute_deletions: Arc<ExecuteDueDeletions>,
        expire_badges: Arc<ExpireStudentBadges>,
        warn_badges: Arc<WarnExpiringStudentBadges>,
        purge_exports: Arc<PurgeExpiredExports>,
    ) -> Self {
        Self {
            purge_evidence,
            execute_deletions,
            expire_badges,
            warn_badges,
            purge_exports,
        }
    }

    pub async fn run(&self, job: Job) -> Result<u64, JobError> {
        Ok(match job {
            Job::PurgeEvidence => self.purge_evidence.execute().await?,
            Job::ExecuteDeletions => self.execute_deletions.execute().await?,
            Job::ExpireBadges => self.expire_badges.execute().await?,
            Job::WarnBadges => self.warn_badges.execute().await?,
            Job::PurgeExports => self.purge_exports.execute().await?,
        })
    }
}

#[cfg(test)]
#[path = "__tests__/jobs.test.rs"]
mod tests;
