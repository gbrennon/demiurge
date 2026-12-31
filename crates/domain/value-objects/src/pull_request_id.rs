use errors::{DomainError, InvalidIdentifier};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PullRequestId(String);

impl PullRequestId {
    pub fn new(value: impl Into<String>) -> Result<Self, DomainError> {
        let value = value.into();
        match value.trim() {
            "" => Err(DomainError::InvalidIdentifier(InvalidIdentifier)),
            value => Ok(Self(value.to_owned())),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::PullRequestId;
    use errors::{DomainError, InvalidIdentifier};

    #[test]
    fn accepts_non_empty_identifier() {
        let id = PullRequestId::new("pr-1").expect("identifier should be valid");

        assert_eq!(id.as_str(), "pr-1");
    }

    #[test]
    fn rejects_empty_identifier() {
        assert_eq!(
            PullRequestId::new(" "),
            Err(DomainError::InvalidIdentifier(InvalidIdentifier))
        );
    }

    #[test]
    fn trims_pull_request_identifier() {
        let id = PullRequestId::new("  42  ").expect("PR id should be valid");

        assert_eq!(id.as_str(), "42");
    }
}
