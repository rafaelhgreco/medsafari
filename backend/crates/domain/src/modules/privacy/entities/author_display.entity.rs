use time::OffsetDateTime;

use crate::modules::badges::{Badge, BadgeType};
use crate::modules::privacy::DisplayMode;
use crate::modules::profile::Situation;

const COMMUNITY_AUTHOR: &str = "Autor da comunidade";
const VERIFIED_AUTHOR: &str = "Autor verificado";
const AT_PUBLICATION: &str = "na data da publicação";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthorAccountState {
    Active,
    /// Desativada, com exclusão agendada ou suspensa: o autor aparece como no modo oculto.
    Inactive,
    Deleted,
}

#[derive(Debug, Clone)]
pub struct AuthorDisplayInput {
    pub mode: DisplayMode,
    pub full_name: Option<String>,
    pub situation: Option<Situation>,
    pub university: Option<String>,
    pub badges: Vec<Badge>,
    /// Selo principal guardado na publicação, usado quando a conta foi excluída.
    pub stored_badge: Option<BadgeType>,
    pub account: AuthorAccountState,
    pub now: OffsetDateTime,
}

/// Dados que só existem no modo público; nunca incluem o número do CRM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicAuthor {
    pub full_name: String,
    pub situation: Option<Situation>,
    pub university: Option<String>,
    pub badges: Vec<BadgeType>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorDisplay {
    pub label: String,
    pub badge: Option<BadgeType>,
    pub badge_note: Option<&'static str>,
    pub public: Option<PublicAuthor>,
}

impl AuthorDisplay {
    /// Monta a exibição do autor na hora de mostrar, nunca gravada na questão.
    pub fn compose(input: AuthorDisplayInput) -> Self {
        if input.account == AuthorAccountState::Deleted {
            return Self {
                label: COMMUNITY_AUTHOR.to_string(),
                badge: input.stored_badge,
                badge_note: input.stored_badge.map(|_| AT_PUBLICATION),
                public: None,
            };
        }
        let active: Vec<Badge> = input
            .badges
            .iter()
            .filter(|badge| badge.is_active(input.now))
            .cloned()
            .collect();
        let primary = Badge::primary_badge(&active).map(|badge| badge.kind);

        let public_name = match (input.mode, input.account, input.full_name) {
            (DisplayMode::Publico, AuthorAccountState::Active, Some(name)) => Some(name),
            _ => None,
        };
        if let Some(full_name) = public_name {
            return Self {
                label: full_name.clone(),
                badge: primary,
                badge_note: None,
                public: Some(PublicAuthor {
                    full_name,
                    situation: input.situation,
                    university: input.university,
                    badges: active.iter().map(|badge| badge.kind).collect(),
                }),
            };
        }
        let label = if primary.is_some() {
            VERIFIED_AUTHOR
        } else {
            COMMUNITY_AUTHOR
        };
        Self {
            label: label.to_string(),
            badge: primary,
            badge_note: None,
            public: None,
        }
    }
}

#[cfg(test)]
#[path = "__tests__/author_display.entity.test.rs"]
mod tests;
