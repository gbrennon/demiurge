use errors::{DomainError, EmptyText};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Repository(String);

impl Repository {
    pub fn new(value: impl Into<String>) -> Result<Self, DomainError> {
        let value = value.into();
        match value.trim() {
            "" => Err(DomainError::EmptyText(EmptyText)),
            value => Ok(Self(value.to_owned())),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::Repository;
    use errors::{DomainError, EmptyText};

    #[test]
    fn accepts_a_repository_identity() {
        let repository = Repository::new("acme/demo").expect("repository should be valid");

        assert_eq!(repository.as_str(), "acme/demo");
    }

    #[test]
    fn rejects_an_empty_repository_identity() {
        assert_eq!(
            Repository::new("  "),
            Err(DomainError::EmptyText(EmptyText))
        );
    }

    #[test]
    fn trims_repository_identity() {
        let repository = Repository::new("  acme/demo  ").expect("repository should be valid");

        assert_eq!(repository.as_str(), "acme/demo");
    }
}
