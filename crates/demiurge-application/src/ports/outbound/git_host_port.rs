use crate::dtos::GitPullRequest;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitHostError {
    Unavailable(String),
    Provider(String),
}

pub trait GitHostPort {
    fn fetch_pull_request(
        &self,
        owner: &str,
        repository: &str,
        number: u64,
    ) -> Result<GitPullRequest, GitHostError>;
}
