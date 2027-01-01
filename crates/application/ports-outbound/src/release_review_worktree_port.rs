use value_objects::{ReleaseReviewWorktreeResponse, WorktreeId};

use crate::VcsError;

/// Outbound contract for releasing the isolated review worktree.
///
/// The infrastructure adapter and application caller are introduced in the
/// follow-up worktree lifecycle task, while this contract remains independently
/// usable by the application layer.
pub trait ReleaseReviewWorktreePort {
    fn execute(&self, worktree_id: &WorktreeId) -> Result<ReleaseReviewWorktreeResponse, VcsError>;
}
