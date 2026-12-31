use crate::{NonEmptyText, PullRequestTarget};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullRequestSnapshot {
    target: PullRequestTarget,
    title: NonEmptyText,
}

impl PullRequestSnapshot {
    pub fn new(target: PullRequestTarget, title: NonEmptyText) -> Self {
        Self { target, title }
    }

    pub fn target(&self) -> &PullRequestTarget {
        &self.target
    }

    pub fn title(&self) -> &NonEmptyText {
        &self.title
    }
}

#[cfg(test)]
mod tests {
    use super::PullRequestSnapshot;
    use crate::{
        BranchName, CommitSha, NonEmptyText, PullRequestId, PullRequestTarget, Repository,
    };

    fn target() -> PullRequestTarget {
        PullRequestTarget::new(
            Repository::new("acme/demo").expect("repository should be valid"),
            PullRequestId::new("42").expect("PR id should be valid"),
            BranchName::new("main").expect("base branch should be valid"),
            BranchName::new("feature/review").expect("head branch should be valid"),
            [
                CommitSha::new("abc123").expect("base SHA should be valid"),
                CommitSha::new("def456").expect("head SHA should be valid"),
            ],
        )
    }

    #[test]
    fn preserves_target_and_title() {
        let snapshot = PullRequestSnapshot::new(
            target(),
            NonEmptyText::new("Improve review flow").expect("title should be valid"),
        );

        assert_eq!(snapshot.target().pull_request_id().as_str(), "42");
        assert_eq!(snapshot.title().as_str(), "Improve review flow");
    }
}
