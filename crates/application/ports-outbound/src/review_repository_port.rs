use value_objects::{RemoveReviewWorktreeResponse, WorktreeId};

use crate::VcsError;

/// Outbound contract for removing an isolated review worktree.
pub trait ReviewRepositoryPort {
    fn remove_review_worktree(
        &self,
        worktree_id: &WorktreeId,
    ) -> Result<RemoveReviewWorktreeResponse, VcsError>;
}
