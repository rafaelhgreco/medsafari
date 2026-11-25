use super::*;
use application::modules::privacy::PublishedQuestionsCounter;
use domain::modules::auth::UserId;
use uuid::Uuid;

#[tokio::test]
async fn ac_47_br_30_the_counter_is_zero_until_the_questions_module_exists() {
    let count = ZeroPublishedQuestions
        .count(UserId(Uuid::from_u128(1)))
        .await
        .unwrap();

    assert_eq!(count, 0);
}
