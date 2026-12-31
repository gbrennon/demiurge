use errors::{DomainError, InvalidBranchName};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BranchName(String);

impl BranchName {
    pub fn new(value: impl Into<String>) -> Result<Self, DomainError> {
        let value = value.into();
        let trimmed = value.trim();
        if trimmed.is_empty() {
            Err(DomainError::InvalidBranchName(InvalidBranchName))
        } else {
            Ok(Self(trimmed.to_owned()))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::BranchName;
    use errors::{DomainError, InvalidBranchName};

    #[test]
    fn accepts_non_empty_branch_name() {
        let branch = BranchName::new("feat/reviews").expect("branch should be valid");

        assert_eq!(branch.as_str(), "feat/reviews");
    }

    #[test]
    fn rejects_empty_branch_name() {
        assert_eq!(
            BranchName::new(" "),
            Err(DomainError::InvalidBranchName(InvalidBranchName))
        );
    }

    #[test]
    fn trims_branch_name() {
        let branch = BranchName::new("  feat/reviews  ").expect("branch name should be valid");

        assert_eq!(branch.as_str(), "feat/reviews");
    }
}
