use super::*;
use crate::modules::health::ports::MockVersionProvider;
use domain::modules::health::AppVersion;
use std::sync::Arc;

fn use_case_with(provider: MockVersionProvider) -> GetHealth {
    GetHealth::new(Arc::new(provider))
}

#[test]
fn ac_05_br_04_returns_version_from_replaced_port() {
    let mut provider = MockVersionProvider::new();
    provider
        .expect_version()
        .times(1)
        .returning(|| Ok(AppVersion::new("1.2.3").unwrap()));

    let health = use_case_with(provider).execute().unwrap();

    assert_eq!(health.version.as_str(), "1.2.3");
}

#[test]
fn ac_01_br_01_reports_status_ok() {
    let mut provider = MockVersionProvider::new();
    provider
        .expect_version()
        .returning(|| Ok(AppVersion::new("0.1.0").unwrap()));

    let health = use_case_with(provider).execute().unwrap();

    assert_eq!(health.status, HealthStatus::Ok);
}

#[test]
fn ac_03_br_05_propagates_version_failure() {
    let mut provider = MockVersionProvider::new();
    provider
        .expect_version()
        .returning(|| Err(VersionError::Unavailable("x".to_string())));

    let result = use_case_with(provider).execute();

    assert!(matches!(result, Err(GetHealthError::Version(_))));
}
