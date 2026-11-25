/// Como o autor aparece nas questões: o modo oculto é o padrão.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DisplayMode {
    Publico,
    #[default]
    Oculto,
}

impl DisplayMode {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "publico" => Some(Self::Publico),
            "oculto" => Some(Self::Oculto),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Publico => "publico",
            Self::Oculto => "oculto",
        }
    }
}

#[cfg(test)]
#[path = "__tests__/display_mode.value_object.test.rs"]
mod tests;
