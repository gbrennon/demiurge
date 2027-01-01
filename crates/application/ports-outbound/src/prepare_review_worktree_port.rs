use value_objects::{PrepareReviewWorktreeResponse, PullRequestTarget};

use crate::VcsError;

pub trait PrepareReviewWorktreePort {
    fn build_review_worktree(
        &self,
        target: &PullRequestTarget,
    ) -> Result<PrepareReviewWorktreeResponse, VcsError>;
}
