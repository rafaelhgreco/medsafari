mod errors;
mod ports;
mod repositories;
mod usecases;

pub use errors::PrivacyAppError;
#[cfg(any(test, feature = "mocks"))]
pub use ports::{MockPublicDisplayTermsPolicy, MockPublishedQuestionsCounter};
pub use ports::{PublicDisplayTermsPolicy, PublishedQuestionsCounter};
pub use repositories::{AuthorRecord, DisplayConsentRepository, PublicAuthorRepository};
#[cfg(any(test, feature = "mocks"))]
pub use repositories::{MockDisplayConsentRepository, MockPublicAuthorRepository};
pub use usecases::{
    DisplayPreview, GetPublicAuthor, PreviewDisplay, PublicAuthorPage, ResolveAuthorDisplay,
    SetDisplayMode,
};
