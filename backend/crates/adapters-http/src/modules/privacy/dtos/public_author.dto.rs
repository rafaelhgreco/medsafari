use application::modules::privacy::PublicAuthorPage;
use serde::Serialize;
use utoipa::ToSchema;

/// Página pública do autor.
#[derive(Debug, Serialize, ToSchema)]
pub struct PublicAuthorResponse {
    pub full_name: String,
    pub situation: Option<String>,
    pub university: Option<String>,
    /// Selo principal.
    pub badge: Option<String>,
    /// Todos os selos ativos.
    pub badges: Vec<String>,
    pub published_questions: u64,
}

impl From<PublicAuthorPage> for PublicAuthorResponse {
    fn from(page: PublicAuthorPage) -> Self {
        let badge = page.display.badge.map(|b| b.as_str().to_string());
        let public = page.display.public;
        Self {
            full_name: public
                .as_ref()
                .map(|p| p.full_name.clone())
                .unwrap_or_default(),
            situation: public
                .as_ref()
                .and_then(|p| p.situation)
                .map(|s| s.as_str().to_string()),
            university: public.as_ref().and_then(|p| p.university.clone()),
            badge,
            badges: public
                .map(|p| p.badges.iter().map(|b| b.as_str().to_string()).collect())
                .unwrap_or_default(),
            published_questions: page.published_questions,
        }
    }
}
