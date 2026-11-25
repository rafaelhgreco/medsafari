use super::*;
use application::modules::notifications::{AccountMailer, NotificationPayload};
use domain::modules::auth::Email;
use domain::modules::notifications::NotificationKind;

#[tokio::test]
async fn ac_67_br_42_log_mailer_accepts_every_kind() {
    let to = Email::parse("ana@exemplo.com").unwrap();
    let payload = NotificationPayload::default().with("code", "123456");

    for kind in NotificationKind::ALL {
        let result = LogAccountMailer.send(&to, kind, &payload).await;

        assert!(result.is_ok());
    }
}
