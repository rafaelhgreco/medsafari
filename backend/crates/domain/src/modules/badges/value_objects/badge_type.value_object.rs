/// Selo concedido a partir de um item verificado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeType {
    Estudante,
    Medico,
    Residente,
    Especialista,
    Mestre,
    Doutor,
}

impl BadgeType {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "estudante" => Some(Self::Estudante),
            "medico" => Some(Self::Medico),
            "residente" => Some(Self::Residente),
            "especialista" => Some(Self::Especialista),
            "mestre" => Some(Self::Mestre),
            "doutor" => Some(Self::Doutor),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Estudante => "estudante",
            Self::Medico => "medico",
            Self::Residente => "residente",
            Self::Especialista => "especialista",
            Self::Mestre => "mestre",
            Self::Doutor => "doutor",
        }
    }

    /// Só escolhe qual selo cabe no cartão da questão; não dá peso a nenhuma questão.
    pub fn priority(&self) -> u8 {
        match self {
            Self::Estudante => 1,
            Self::Medico => 2,
            Self::Residente => 3,
            Self::Especialista => 4,
            Self::Mestre => 5,
            Self::Doutor => 6,
        }
    }
}

#[cfg(test)]
#[path = "__tests__/badge_type.value_object.test.rs"]
mod tests;
