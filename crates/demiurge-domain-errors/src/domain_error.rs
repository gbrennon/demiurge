#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomainError(DomainErrorKind);

#[derive(Debug, Clone, PartialEq, Eq)]
enum DomainErrorKind {
    EmptyText,
    InvalidIdentifier,
    InvalidBranchName,
    InvalidCommitSha,
    DuplicateReviewId,
    DuplicateFindingId,
    ReviewNotFound,
    FindingNotFound,
}

impl DomainError {
    pub const EMPTY_TEXT: Self = Self(DomainErrorKind::EmptyText);
    pub const INVALID_IDENTIFIER: Self = Self(DomainErrorKind::InvalidIdentifier);
    pub const INVALID_BRANCH_NAME: Self = Self(DomainErrorKind::InvalidBranchName);
    pub const INVALID_COMMIT_SHA: Self = Self(DomainErrorKind::InvalidCommitSha);
    pub const DUPLICATE_REVIEW_ID: Self = Self(DomainErrorKind::DuplicateReviewId);
    pub const DUPLICATE_FINDING_ID: Self = Self(DomainErrorKind::DuplicateFindingId);
    pub const REVIEW_NOT_FOUND: Self = Self(DomainErrorKind::ReviewNotFound);
    pub const FINDING_NOT_FOUND: Self = Self(DomainErrorKind::FindingNotFound);
}

#[cfg(test)]
mod tests {
    use super::DomainError;

    #[test]
    fn exposes_all_domain_error_kinds() {
        assert_ne!(DomainError::EMPTY_TEXT, DomainError::INVALID_IDENTIFIER);
        assert_ne!(
            DomainError::INVALID_BRANCH_NAME,
            DomainError::INVALID_COMMIT_SHA
        );
        assert_ne!(
            DomainError::DUPLICATE_REVIEW_ID,
            DomainError::DUPLICATE_FINDING_ID
        );
        assert_ne!(
            DomainError::REVIEW_NOT_FOUND,
            DomainError::FINDING_NOT_FOUND
        );
    }
}
