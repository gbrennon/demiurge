use aggregates::PullRequest;
use value_objects::{NonEmptyText, PullRequestId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PullRequestError {
    Unavailable(String),
    Provider(String),
}

pub trait PullRequestPort {
    fn fetch_pull_request(
        &self,
        owner: &NonEmptyText,
        repository: &NonEmptyText,
        number: &PullRequestId,
    ) -> Result<PullRequest, PullRequestError>;
}
