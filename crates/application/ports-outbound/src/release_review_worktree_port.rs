use value_objects::{PullRequestTarget, ReleaseReviewWorktreeResponse};

use crate::VcsError;

pub trait ReleaseReviewWorktreePort {
    fn close_review_worktree(
        &self,
        target: &PullRequestTarget,
    ) -> Result<ReleaseReviewWorktreeResponse, VcsError>;
}
