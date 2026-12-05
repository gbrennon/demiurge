use crate::error_kinds::{
    DuplicateFindingId, DuplicateReviewId, EmptyText, FindingNotFound, InvalidBranchName,
    InvalidCommitSha, InvalidFindingStatusTransition, InvalidIdentifier,
    InvalidReviewVerdictTransition, ReviewNotFound,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainError {
    EmptyText(EmptyText),
    InvalidIdentifier(InvalidIdentifier),
    InvalidBranchName(InvalidBranchName),
    InvalidCommitSha(InvalidCommitSha),
    DuplicateReviewId(DuplicateReviewId),
    DuplicateFindingId(DuplicateFindingId),
    ReviewNotFound(ReviewNotFound),
    FindingNotFound(FindingNotFound),
    InvalidFindingStatusTransition(InvalidFindingStatusTransition),
    InvalidReviewVerdictTransition(InvalidReviewVerdictTransition),
}

#[cfg(test)]
mod tests {
    use super::DomainError;
    use crate::error_kinds::{
        DuplicateFindingId, DuplicateReviewId, EmptyText, FindingNotFound, InvalidBranchName,
        InvalidCommitSha, InvalidFindingStatusTransition, InvalidIdentifier,
        InvalidReviewVerdictTransition, ReviewNotFound,
    };

    #[test]
    fn constructs_all_domain_error_variants() {
        assert_eq!(
            DomainError::EmptyText(EmptyText),
            DomainError::EmptyText(EmptyText)
        );
        assert_eq!(
            DomainError::InvalidIdentifier(InvalidIdentifier),
            DomainError::InvalidIdentifier(InvalidIdentifier)
        );
        assert_eq!(
            DomainError::InvalidBranchName(InvalidBranchName),
            DomainError::InvalidBranchName(InvalidBranchName)
        );
        assert_eq!(
            DomainError::InvalidCommitSha(InvalidCommitSha),
            DomainError::InvalidCommitSha(InvalidCommitSha)
        );
        assert_eq!(
            DomainError::DuplicateReviewId(DuplicateReviewId),
            DomainError::DuplicateReviewId(DuplicateReviewId)
        );
        assert_eq!(
            DomainError::DuplicateFindingId(DuplicateFindingId),
            DomainError::DuplicateFindingId(DuplicateFindingId)
        );
        assert_eq!(
            DomainError::ReviewNotFound(ReviewNotFound),
            DomainError::ReviewNotFound(ReviewNotFound)
        );
        assert_eq!(
            DomainError::FindingNotFound(FindingNotFound),
            DomainError::FindingNotFound(FindingNotFound)
        );
        assert_eq!(
            DomainError::InvalidFindingStatusTransition(InvalidFindingStatusTransition),
            DomainError::InvalidFindingStatusTransition(InvalidFindingStatusTransition)
        );
        assert_eq!(
            DomainError::InvalidReviewVerdictTransition(InvalidReviewVerdictTransition),
            DomainError::InvalidReviewVerdictTransition(InvalidReviewVerdictTransition)
        );
    }
}
