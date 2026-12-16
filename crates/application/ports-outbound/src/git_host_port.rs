use entities::GitPullRequest;
use value_objects::{NonEmptyText, PullRequestId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitHostError {
    Unavailable(String),
    Provider(String),
}

pub trait GitHostPort {
    fn fetch_pull_request(
        &self,
        owner: &NonEmptyText,
        repository: &NonEmptyText,
        number: &PullRequestId,
    ) -> Result<GitPullRequest, GitHostError>;
}
