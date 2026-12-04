use demiurge_domain_errors::DomainError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchName(String);

impl BranchName {
    pub fn new(value: impl Into<String>) -> Result<Self, DomainError> {
        let value = value.into();
        match value.trim().is_empty() {
            true => Err(DomainError::INVALID_BRANCH_NAME),
            false => Ok(Self(value)),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::BranchName;
    use demiurge_domain_errors::DomainError;

    #[test]
    fn accepts_non_empty_branch_name() {
        let branch = BranchName::new("feature/reviews").expect("branch should be valid");

        assert_eq!(branch.as_str(), "feature/reviews");
    }

    #[test]
    fn rejects_empty_branch_name() {
        assert_eq!(BranchName::new(" "), Err(DomainError::INVALID_BRANCH_NAME));
    }
}
