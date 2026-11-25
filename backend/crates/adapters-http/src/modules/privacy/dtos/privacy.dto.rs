use application::modules::privacy::DisplayPreview;
use domain::modules::privacy::{AuthorDisplay, PublicAuthor};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Dados que só existem no modo público; nunca incluem o número do CRM.
#[derive(Debug, Serialize, ToSchema)]
pub struct PublicAuthorDto {
    pub full_name: String,
    pub situation: Option<String>,
    pub university: Option<String>,
    pub badges: Vec<String>,
}

impl From<&PublicAuthor> for PublicAuthorDto {
    fn from(author: &PublicAuthor) -> Self {
        Self {
            full_name: author.full_name.clone(),
            situation: author.situation.map(|s| s.as_str().to_string()),
            university: author.university.clone(),
            badges: author
                .badges
                .iter()
                .map(|b| b.as_str().to_string())
                .collect(),
        }
    }
}

/// Como o autor aparece numa questão.
#[derive(Debug, Serialize, ToSchema)]
pub struct AuthorDisplayDto {
    /// "Autor verificado", "Autor da comunidade" ou o nome completo (modo público).
    pub label: String,
    /// Selo principal, o que cabe no cartão da questão.
    pub badge: Option<String>,
    pub badge_note: Option<String>,
    pub public: Option<PublicAuthorDto>,
}

impl From<&AuthorDisplay> for AuthorDisplayDto {
    fn from(display: &AuthorDisplay) -> Self {
        Self {
            label: display.label.clone(),
            badge: display.badge.map(|b| b.as_str().to_string()),
            badge_note: display.badge_note.map(str::to_string),
            public: display.public.as_ref().map(PublicAuthorDto::from),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DisplayPreviewResponse {
    /// Identificador da página pública (`GET /api/authors/{public_id}`); nulo até o perfil existir.
    pub public_id: Option<uuid::Uuid>,
    pub public: AuthorDisplayDto,
    pub hidden: AuthorDisplayDto,
}

impl From<DisplayPreview> for DisplayPreviewResponse {
    fn from(preview: DisplayPreview) -> Self {
        Self {
            public_id: preview.public_id,
            public: AuthorDisplayDto::from(&preview.public),
            hidden: AuthorDisplayDto::from(&preview.hidden),
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SetDisplayModeBody {
    /// `publico` ou `oculto`.
    pub mode: String,
    /// Versão do termo de exibição pública aceita; obrigatória para o modo público.
    pub accepted_public_display_terms: Option<String>,
}
