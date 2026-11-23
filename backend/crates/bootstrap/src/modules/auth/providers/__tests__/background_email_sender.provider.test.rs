use super::*;

use application::modules::auth::{EmailSender, MockEmailSender};
use application::shared::PortError;

use domain::modules::auth::{AccessCode, Email};

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use std::time::Duration;

#[tokio::test]
async fn ac_02_br_04_background_sender_returns_even_when_inner_fails() {
    let attempted = Arc::new(AtomicBool::new(false));
    let flag = attempted.clone();
    let mut inner = MockEmailSender::new();
    inner.expect_send_access().returning(move |_, _, _, _| {
        flag.store(true, Ordering::SeqCst);
        Err(PortError::Infra("smtp fora do ar".into()))
    });
    let sender = BackgroundEmailSender::new(Arc::new(inner));

    let result = sender
        .send_access(
            &Email::parse("ana@exemplo.com").unwrap(),
            "http://localhost/x?token=t",
            &AccessCode::parse("483920").unwrap(),
            15,
        )
        .await;

    assert!(result.is_ok());
    tokio::time::timeout(Duration::from_secs(2), async {
        while !attempted.load(Ordering::SeqCst) {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("the inner sender must still be attempted in the background");
}
