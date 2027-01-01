use value_objects::{PullRequestTarget, ReleaseReviewWorktreeResponse};

use crate::VcsError;

/// Outbound contract for releasing the isolated review worktree.
///
/// The infrastructure adapter and application caller are introduced in the
/// follow-up worktree lifecycle task, while this contract remains independently
/// usable by the application layer.
pub trait ReleaseReviewWorktreePort {
    fn close_review_worktree(
        &self,
        target: &PullRequestTarget,
    ) -> Result<ReleaseReviewWorktreeResponse, VcsError>;
}
