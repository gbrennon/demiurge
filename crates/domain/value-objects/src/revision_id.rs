use errors::{DomainError, EmptyText};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RevisionId(String);

impl RevisionId {
    pub fn new(value: impl Into<String>) -> Result<Self, DomainError> {
        let value = value.into();
        match value.trim() {
            "" => Err(DomainError::EmptyText(EmptyText)),
            _ => Ok(Self(value)),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::RevisionId;
    use errors::{DomainError, EmptyText};

    #[test]
    fn accepts_a_revision_identifier() {
        let revision = RevisionId::new("base").expect("revision should be valid");

        assert_eq!(revision.as_str(), "base");
    }

    #[test]
    fn rejects_an_empty_revision_identifier() {
        assert_eq!(RevisionId::new(" "), Err(DomainError::EmptyText(EmptyText)));
    }
}
