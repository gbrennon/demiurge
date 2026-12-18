use errors::{DomainError, EmptyText};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RepositoryPath(String);

impl RepositoryPath {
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
    use super::RepositoryPath;
    use errors::{DomainError, EmptyText};

    #[test]
    fn accepts_a_repository_path() {
        let path = RepositoryPath::new("/tmp/repository").expect("path should be valid");

        assert_eq!(path.as_str(), "/tmp/repository");
    }

    #[test]
    fn rejects_an_empty_repository_path() {
        assert_eq!(
            RepositoryPath::new("  "),
            Err(DomainError::EmptyText(EmptyText))
        );
    }
}
