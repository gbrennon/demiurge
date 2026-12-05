mod domain_error;
mod error_kinds;

pub use domain_error::DomainError;
pub use error_kinds::{
    DuplicateFindingId, DuplicateReviewId, EmptyText, FindingNotFound, InvalidBranchName,
    InvalidCommitSha, InvalidFindingStatusTransition, InvalidIdentifier,
    InvalidReviewVerdictTransition, ReviewNotFound,
};
