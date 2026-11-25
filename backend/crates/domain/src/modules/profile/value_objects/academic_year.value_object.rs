use crate::modules::profile::ProfileError;

/// Ano com quatro dígitos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct AcademicYear(i32);

impl AcademicYear {
    pub fn parse(year: i32) -> Result<Self, ProfileError> {
        if (1000..=9999).contains(&year) {
            Ok(Self(year))
        } else {
            Err(ProfileError::InvalidYear)
        }
    }

    pub fn value(&self) -> i32 {
        self.0
    }
}

#[cfg(test)]
#[path = "__tests__/academic_year.value_object.test.rs"]
mod tests;
