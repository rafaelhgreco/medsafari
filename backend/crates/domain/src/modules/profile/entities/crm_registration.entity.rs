use uuid::Uuid;

use crate::modules::profile::{BrazilianUf, CrmNumber};

/// Inscrição no CRM informada pelo usuário; o mesmo usuário pode ter várias, em UFs diferentes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrmRegistration {
    pub id: Uuid,
    pub number: CrmNumber,
    pub uf: BrazilianUf,
}

impl CrmRegistration {
    pub fn new(id: Uuid, number: CrmNumber, uf: BrazilianUf) -> Self {
        Self { id, number, uf }
    }
}

#[cfg(test)]
#[path = "__tests__/crm_registration.entity.test.rs"]
mod tests;
