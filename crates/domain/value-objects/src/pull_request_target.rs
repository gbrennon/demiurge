use crate::{BranchName, CommitSha, PullRequestId, Repository};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullRequestTarget {
    repository: Repository,
    pull_request_id: PullRequestId,
    base_branch: BranchName,
    base_sha: CommitSha,
    head_branch: BranchName,
    head_sha: CommitSha,
}

impl PullRequestTarget {
    pub fn new(
        repository: Repository,
        pull_request_id: PullRequestId,
        base_branch: BranchName,
        head_branch: BranchName,
        revisions: [CommitSha; 2],
    ) -> Self {
        let [base_sha, head_sha] = revisions;

        Self {
            repository,
            pull_request_id,
            base_branch,
            base_sha,
            head_branch,
            head_sha,
        }
    }

    pub fn repository(&self) -> &Repository {
        &self.repository
    }

    pub fn pull_request_id(&self) -> &PullRequestId {
        &self.pull_request_id
    }

    pub fn base_branch(&self) -> &BranchName {
        &self.base_branch
    }

    pub fn base_sha(&self) -> &CommitSha {
        &self.base_sha
    }

    pub fn head_branch(&self) -> &BranchName {
        &self.head_branch
    }

    pub fn head_sha(&self) -> &CommitSha {
        &self.head_sha
    }
}

#[cfg(test)]
mod tests {
    use super::PullRequestTarget;
    use crate::{BranchName, CommitSha, PullRequestId, Repository};

    #[test]
    fn preserves_repository_refs_and_exact_revisions() {
        let target = PullRequestTarget::new(
            Repository::new("acme/demo").expect("repository should be valid"),
            PullRequestId::new("42").expect("PR id should be valid"),
            BranchName::new("main").expect("base branch should be valid"),
            BranchName::new("feature/review").expect("head branch should be valid"),
            [
                CommitSha::new("abc123").expect("base SHA should be valid"),
                CommitSha::new("def456").expect("head SHA should be valid"),
            ],
        );

        assert_eq!(target.repository().as_str(), "acme/demo");
        assert_eq!(target.pull_request_id().as_str(), "42");
        assert_eq!(target.base_branch().as_str(), "main");
        assert_eq!(target.base_sha().as_str(), "abc123");
        assert_eq!(target.head_branch().as_str(), "feature/review");
        assert_eq!(target.head_sha().as_str(), "def456");
    }
}
