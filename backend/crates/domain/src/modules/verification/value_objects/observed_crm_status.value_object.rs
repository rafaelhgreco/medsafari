/// Situação do CRM vista pela curadoria na Busca por Médicos; só `ativa` gera selo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservedCrmStatus(String);

impl ObservedCrmStatus {
    pub fn parse(raw: &str) -> Self {
        Self(raw.trim().to_lowercase())
    }

    pub fn grants_badge(&self) -> bool {
        self.0 == "ativa"
    }

    pub fn as_text(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
#[path = "__tests__/observed_crm_status.value_object.test.rs"]
mod tests;
