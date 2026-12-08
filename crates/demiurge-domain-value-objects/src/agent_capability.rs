use demiurge_domain_errors::{DomainError, EmptyText};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AgentCapability(String);

impl AgentCapability {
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
    use super::AgentCapability;
    use demiurge_domain_errors::{DomainError, EmptyText};

    #[test]
    fn accepts_non_empty_capability() {
        let capability = AgentCapability::new("inspect-diff").expect("capability should be valid");

        assert_eq!(capability.as_str(), "inspect-diff");
    }

    #[test]
    fn rejects_empty_capability() {
        assert_eq!(
            AgentCapability::new(" "),
            Err(DomainError::EmptyText(EmptyText))
        );
    }
}
