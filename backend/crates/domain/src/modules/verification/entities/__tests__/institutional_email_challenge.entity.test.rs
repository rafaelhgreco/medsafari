use super::*;
use time::macros::datetime;
use uuid::Uuid;

const NOW: time::OffsetDateTime = datetime!(2026-11-02 10:00 UTC);

fn challenge() -> InstitutionalEmailChallenge {
    InstitutionalEmailChallenge::new(
        Uuid::nil(),
        Uuid::nil(),
        "ana@usp.br".into(),
        "hash".into(),
        NOW + time::Duration::minutes(15),
    )
}

#[test]
fn ac_10_br_12_code_confirms_once() {
    let mut challenge = challenge();

    assert_eq!(challenge.attempt(true, NOW, 5), ChallengeOutcome::Confirmed);
    assert_eq!(challenge.attempt(true, NOW, 5), ChallengeOutcome::Expired);
}

#[test]
fn ac_11_br_12_challenge_locks_after_five_wrong_codes() {
    let mut challenge = challenge();

    assert_eq!(
        challenge.attempt(false, NOW, 5),
        ChallengeOutcome::Wrong { remaining: 4 }
    );
    for _ in 0..3 {
        challenge.attempt(false, NOW, 5);
    }
    assert_eq!(
        challenge.attempt(false, NOW, 5),
        ChallengeOutcome::Wrong { remaining: 0 }
    );
    assert_eq!(challenge.attempt(true, NOW, 5), ChallengeOutcome::Exhausted);
}

#[test]
fn ac_10_br_12_expired_challenge_is_refused() {
    let mut challenge = challenge();

    let outcome = challenge.attempt(true, NOW + time::Duration::minutes(16), 5);

    assert_eq!(outcome, ChallengeOutcome::Expired);
}
