use aggregates::PullRequest;
use value_objects::{NonEmptyText, PullRequestId, RepositoryOperationResult};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PullRequestError {
    Unavailable(String),
    Provider(String),
}

pub trait PullRequestPort: Send + Sync {
    fn fetch_pull_request(
        &self,
        owner: &NonEmptyText,
        repository: &NonEmptyText,
        number: &PullRequestId,
    ) -> Result<PullRequest, PullRequestError>;

    fn fetch_pull_request_diff(
        &self,
        owner: &NonEmptyText,
        repository: &NonEmptyText,
        number: &PullRequestId,
    ) -> Result<RepositoryOperationResult, PullRequestError>;

    fn publish_review_comment(
        &self,
        owner: &NonEmptyText,
        repository: &NonEmptyText,
        number: &PullRequestId,
        body: &NonEmptyText,
    ) -> Result<NonEmptyText, PullRequestError>;
}
