use demiurge_domain_errors::{DomainError, InvalidCommitSha};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitSha(String);

impl CommitSha {
    pub fn new(value: impl Into<String>) -> Result<Self, DomainError> {
        let value = value.into();
        let is_hex =
            !value.is_empty() && value.chars().all(|character| character.is_ascii_hexdigit());
        match is_hex {
            true => Ok(Self(value)),
            false => Err(DomainError::InvalidCommitSha(InvalidCommitSha)),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::CommitSha;
    use demiurge_domain_errors::{DomainError, InvalidCommitSha};

    #[test]
    fn accepts_hexadecimal_commit_sha() {
        let sha = CommitSha::new("abc123").expect("commit SHA should be valid");

        assert_eq!(sha.as_str(), "abc123");
    }

    #[test]
    fn rejects_non_hexadecimal_commit_sha() {
        assert_eq!(
            CommitSha::new("not-a-sha"),
            Err(DomainError::InvalidCommitSha(InvalidCommitSha))
        );
    }
}
