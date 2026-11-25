mod ports;
mod repositories;
mod usecases;

pub use ports::{
    EmailSender, IdGenerator, SecretGenerator, TermsPolicy, TermsVersions, TokenHasher,
};
#[cfg(any(test, feature = "mocks"))]
pub use ports::{
    MockEmailSender, MockIdGenerator, MockSecretGenerator, MockTermsPolicy, MockTokenHasher,
};
pub use repositories::{
    Acceptance, CodeOutcome, ConsumeOutcome, Document, LoginRequestRepository, NewLoginRequest,
    NewSession, NewUser, PendingSignupRepository, SessionRecord, SessionRepository, User,
    UserRepository,
};
#[cfg(any(test, feature = "mocks"))]
pub use repositories::{
    MockLoginRequestRepository, MockPendingSignupRepository, MockSessionRepository,
    MockUserRepository,
};
pub use usecases::{
    AcceptTerms, AcceptedTerms, AccessError, CompleteSignup, Credential, IssuedSession, Principal,
    RequestAccess, RequestAccessError, SessionError, SessionService, SessionView, SignupError,
    TermsError, VerifyAccess, VerifyError, VerifyOutcome,
};
