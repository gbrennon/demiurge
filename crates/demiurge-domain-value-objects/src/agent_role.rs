use demiurge_domain_errors::{DomainError, EmptyText};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AgentRole(String);

impl AgentRole {
    pub fn new(value: impl Into<String>) -> Result<Self, DomainError> {
        let value = value.into();
        match value.trim().is_empty() {
            true => Err(DomainError::EmptyText(EmptyText)),
            false => Ok(Self(value)),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::AgentRole;
    use demiurge_domain_errors::{DomainError, EmptyText};

    #[test]
    fn accepts_non_empty_role() {
        let role = AgentRole::new("reviewer").expect("role should be valid");

        assert_eq!(role.as_str(), "reviewer");
    }

    #[test]
    fn rejects_empty_role() {
        assert_eq!(AgentRole::new(" "), Err(DomainError::EmptyText(EmptyText)));
    }
}
