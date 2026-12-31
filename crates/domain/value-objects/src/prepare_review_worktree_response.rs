use crate::{ReviewDiff, WorktreeId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrepareReviewWorktreeResponse {
    worktree_id: WorktreeId,
    diff: ReviewDiff,
}

impl PrepareReviewWorktreeResponse {
    pub fn new(worktree_id: WorktreeId, diff: ReviewDiff) -> Self {
        Self { worktree_id, diff }
    }

    pub fn worktree_id(&self) -> &WorktreeId {
        &self.worktree_id
    }

    pub fn diff(&self) -> &ReviewDiff {
        &self.diff
    }
}

#[cfg(test)]
mod tests {
    use super::PrepareReviewWorktreeResponse;
    use crate::{ReviewDiff, WorktreeId};

    #[test]
    fn preserves_worktree_identity_and_diff() {
        let response = PrepareReviewWorktreeResponse::new(
            WorktreeId::new("review-acme-demo-42").expect("worktree should be valid"),
            ReviewDiff::new("+updated\n"),
        );

        assert_eq!(response.worktree_id().as_str(), "review-acme-demo-42");
        assert_eq!(response.diff().as_str(), "+updated\n");
    }
}
