use errors::{DomainError, InvalidIdentifier};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct WorktreeId(String);

impl WorktreeId {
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
    use super::WorktreeId;
    use errors::{DomainError, InvalidIdentifier};

    #[test]
    fn accepts_a_worktree_identifier() {
        let worktree = WorktreeId::new("review-acme-demo-42").expect("identifier should be valid");

        assert_eq!(worktree.as_str(), "review-acme-demo-42");
    }

    #[test]
    fn rejects_an_empty_worktree_identifier() {
        assert_eq!(
            WorktreeId::new(" "),
            Err(DomainError::InvalidIdentifier(InvalidIdentifier))
        );
    }

    #[test]
    fn trims_worktree_identifier() {
        let worktree =
            WorktreeId::new("  review-acme-demo-42  ").expect("identifier should be valid");

        assert_eq!(worktree.as_str(), "review-acme-demo-42");
    }
}
