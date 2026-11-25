use super::*;

use std::sync::Arc;

use application::AuthSettings;
use application::modules::account::{
    ExecuteDueDeletions, MockAccountRepository, MockDataExportRepository, PurgeExpiredExports,
};
use application::modules::badges::{
    ExpireStudentBadges, MockBadgeRepository, WarnExpiringStudentBadges,
};
use application::modules::notifications::{
    DispatchNotification, MockAccountMailer, MockNotificationRepository,
};
use application::modules::verification::{
    MockFileStorage, MockVerificationRepository, PurgeExpiredEvidence,
};
use application::shared::MockClock;
use time::macros::datetime;

struct Fakes {
    verifications: MockVerificationRepository,
    accounts: MockAccountRepository,
    badges: MockBadgeRepository,
    exports: MockDataExportRepository,
}

impl Fakes {
    fn new() -> Self {
        Self {
            verifications: MockVerificationRepository::new(),
            accounts: MockAccountRepository::new(),
            badges: MockBadgeRepository::new(),
            exports: MockDataExportRepository::new(),
        }
    }

    fn runner(self) -> JobRunner {
        let mut clock = MockClock::new();
        clock
            .expect_now()
            .returning(|| datetime!(2026-11-25 10:00 UTC));
        let clock = Arc::new(clock);
        let storage = Arc::new(MockFileStorage::new());
        let dispatch = Arc::new(DispatchNotification::new(
            Arc::new(MockNotificationRepository::new()),
            Arc::new(MockAccountMailer::new()),
            clock.clone(),
        ));
        let badges = Arc::new(self.badges);
        JobRunner::new(
            Arc::new(PurgeExpiredEvidence::new(
                Arc::new(self.verifications),
                storage.clone(),
                clock.clone(),
            )),
            Arc::new(ExecuteDueDeletions::new(
                Arc::new(self.accounts),
                storage.clone(),
                dispatch.clone(),
                clock.clone(),
            )),
            Arc::new(ExpireStudentBadges::new(badges.clone(), clock.clone())),
            Arc::new(WarnExpiringStudentBadges::new(
                badges,
                dispatch,
                clock.clone(),
                AuthSettings::default(),
            )),
            Arc::new(PurgeExpiredExports::new(
                Arc::new(self.exports),
                storage,
                clock,
            )),
        )
    }
}

#[test]
fn job_parse_accepts_all_names() {
    for (name, job) in [
        ("purge-evidence", Job::PurgeEvidence),
        ("execute-deletions", Job::ExecuteDeletions),
        ("expire-badges", Job::ExpireBadges),
        ("warn-badges", Job::WarnBadges),
        ("purge-exports", Job::PurgeExports),
    ] {
        assert_eq!(Job::parse(name), Some(job));
        assert_eq!(job.name(), name);
    }
    assert_eq!(Job::ALL.len(), 5);
}

#[test]
fn job_parse_rejects_unknown_name() {
    assert_eq!(Job::parse("apagar-tudo"), None);
    assert_eq!(Job::parse(""), None);
}

#[tokio::test]
async fn ac_29_br_22_purge_evidence_job_calls_the_use_case() {
    let mut fakes = Fakes::new();
    fakes
        .verifications
        .expect_expired_evidence()
        .times(1)
        .returning(|_| Ok(vec![]));

    let processed = fakes.runner().run(Job::PurgeEvidence).await.unwrap();

    assert_eq!(processed, 0);
}

#[tokio::test]
async fn ac_59_br_37_execute_deletions_job_calls_the_use_case() {
    let mut fakes = Fakes::new();
    fakes
        .accounts
        .expect_due_for_deletion()
        .times(1)
        .returning(|_, _| Ok(vec![]));

    let processed = fakes.runner().run(Job::ExecuteDeletions).await.unwrap();

    assert_eq!(processed, 0);
}

#[tokio::test]
async fn ac_41_br_13_expire_badges_job_reports_how_many_expired() {
    let mut fakes = Fakes::new();
    fakes
        .badges
        .expect_revoke_expired()
        .times(1)
        .returning(|_| Ok(3));

    let processed = fakes.runner().run(Job::ExpireBadges).await.unwrap();

    assert_eq!(processed, 3);
}

#[tokio::test]
async fn ac_42_br_13_warn_badges_job_calls_the_use_case() {
    let mut fakes = Fakes::new();
    fakes
        .badges
        .expect_expiring_students()
        .times(1)
        .returning(|_, _| Ok(vec![]));

    let processed = fakes.runner().run(Job::WarnBadges).await.unwrap();

    assert_eq!(processed, 0);
}

#[tokio::test]
async fn ac_66_br_41_purge_exports_job_calls_the_use_case() {
    let mut fakes = Fakes::new();
    fakes
        .exports
        .expect_expired()
        .times(1)
        .returning(|_| Ok(vec![]));

    let processed = fakes.runner().run(Job::PurgeExports).await.unwrap();

    assert_eq!(processed, 0);
}

#[tokio::test]
async fn br_37_a_failing_job_reports_the_error() {
    let mut fakes = Fakes::new();
    fakes
        .badges
        .expect_revoke_expired()
        .returning(|_| Err(application::shared::PortError::Infra("down".into())));

    let result = fakes.runner().run(Job::ExpireBadges).await;

    assert!(result.is_err());
}
