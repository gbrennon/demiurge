use crate::GitHostCredentialProvider;
use aggregates::PullRequest;
use ports_outbound::{PullRequestError, PullRequestPort};
use serde_json::{Value, json};
use value_objects::{
    BranchName, CommitSha, NonEmptyText, PullRequestId, RepositoryOperationResult,
};

const PULL_REQUESTS_PATH: &str = "/api/v1/repos";

/// Git-host adapter for Forgejo-compatible pull-request APIs.
pub struct ForgejoGitHost {
    endpoint: String,
    credentials: Box<dyn GitHostCredentialProvider>,
}

impl ForgejoGitHost {
    /// Creates an adapter with an endpoint and request-time credential provider.
    pub fn new(
        endpoint: impl Into<String>,
        credentials: Box<dyn GitHostCredentialProvider>,
    ) -> Self {
        Self {
            endpoint: endpoint.into(),
            credentials,
        }
    }

    fn repository_url(&self, owner: &NonEmptyText, repository: &NonEmptyText) -> String {
        format!(
            "{}/{}/{}/{}",
            self.endpoint.trim_end_matches('/'),
            PULL_REQUESTS_PATH.trim_matches('/'),
            owner.as_str(),
            repository.as_str()
        )
    }

    fn pull_request_url(
        &self,
        owner: &NonEmptyText,
        repository: &NonEmptyText,
        number: &PullRequestId,
    ) -> String {
        format!(
            "{}/pulls/{}",
            self.repository_url(owner, repository),
            number.as_str()
        )
    }

    fn diff_url(
        &self,
        owner: &NonEmptyText,
        repository: &NonEmptyText,
        number: &PullRequestId,
    ) -> String {
        format!("{}.diff", self.pull_request_url(owner, repository, number))
    }

    fn comment_url(
        &self,
        owner: &NonEmptyText,
        repository: &NonEmptyText,
        number: &PullRequestId,
    ) -> String {
        format!(
            "{}/issues/{}/comments",
            self.repository_url(owner, repository),
            number.as_str()
        )
    }

    fn repository_name(&self, owner: &NonEmptyText, repository: &NonEmptyText) -> String {
        format!("{}/{}", owner.as_str(), repository.as_str())
    }

    fn authorization(
        &self,
        owner: &NonEmptyText,
        repository: &NonEmptyText,
    ) -> Result<Option<String>, PullRequestError> {
        self.credentials
            .token_for(&self.repository_name(owner, repository))
    }

    fn get_response(
        &self,
        url: &str,
        owner: &NonEmptyText,
        repository: &NonEmptyText,
    ) -> Result<ureq::Response, PullRequestError> {
        let token = self.authorization(owner, repository)?;
        match token.as_deref() {
            Some(token) => ureq::get(url)
                .set("Authorization", &format!("token {token}"))
                .call(),
            None => ureq::get(url).call(),
        }
        .map_err(|error| PullRequestError::Unavailable(error.to_string()))
    }

    fn get_pull_request_response(
        &self,
        owner: &NonEmptyText,
        repository: &NonEmptyText,
        number: &PullRequestId,
    ) -> Result<ureq::Response, PullRequestError> {
        let url = self.pull_request_url(owner, repository, number);
        self.get_response(&url, owner, repository)
    }

    fn parse_pull_request(&self, body: &Value) -> Result<PullRequest, PullRequestError> {
        let (id, title) = Self::parse_identity(body)?;
        let (source_branch, target_branch, head_commit) = Self::parse_branches(body)?;
        Ok(PullRequest::new(
            id,
            title,
            source_branch,
            target_branch,
            head_commit,
        ))
    }

    fn parse_identity(body: &Value) -> Result<(PullRequestId, NonEmptyText), PullRequestError> {
        let number = Self::required_number(body, "number")?;
        let title = Self::parse_title(body)?;
        let id = Self::parse_pull_request_id(number)?;
        Ok((id, title))
    }

    fn parse_branches(
        body: &Value,
    ) -> Result<(BranchName, BranchName, CommitSha), PullRequestError> {
        let source_branch = Self::parse_source_branch(body)?;
        let target_branch = Self::parse_target_branch(body)?;
        let head_commit = Self::parse_head_commit(body)?;
        Ok((source_branch, target_branch, head_commit))
    }

    fn parse_title(body: &Value) -> Result<NonEmptyText, PullRequestError> {
        NonEmptyText::new(Self::required_string(body, "title")?).map_err(|_| {
            PullRequestError::Provider("Git host response contained an invalid title".to_owned())
        })
    }

    fn parse_source_branch(body: &Value) -> Result<BranchName, PullRequestError> {
        BranchName::new(Self::required_nested_string(body, "head", "ref")?).map_err(|_| {
            PullRequestError::Provider(
                "Git host response contained an invalid source branch".to_owned(),
            )
        })
    }

    fn parse_target_branch(body: &Value) -> Result<BranchName, PullRequestError> {
        BranchName::new(Self::required_nested_string(body, "base", "ref")?).map_err(|_| {
            PullRequestError::Provider(
                "Git host response contained an invalid target branch".to_owned(),
            )
        })
    }

    fn parse_head_commit(body: &Value) -> Result<CommitSha, PullRequestError> {
        CommitSha::new(Self::required_nested_string(body, "head", "sha")?).map_err(|_| {
            PullRequestError::Provider(
                "Git host response contained an invalid head commit".to_owned(),
            )
        })
    }

    fn parse_pull_request_id(number: u64) -> Result<PullRequestId, PullRequestError> {
        PullRequestId::new(number.to_string()).map_err(|_| {
            PullRequestError::Provider(
                "Git host response contained an invalid pull request number".to_owned(),
            )
        })
    }

    fn required_number(body: &Value, field: &str) -> Result<u64, PullRequestError> {
        body.get(field)
            .and_then(Value::as_u64)
            .ok_or_else(|| PullRequestError::Provider(format!("Git host response omitted {field}")))
    }

    fn required_string(body: &Value, field: &str) -> Result<String, PullRequestError> {
        body.get(field)
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| PullRequestError::Provider(format!("Git host response omitted {field}")))
    }

    fn required_nested_string(
        body: &Value,
        object_field: &str,
        field: &str,
    ) -> Result<String, PullRequestError> {
        body.get(object_field)
            .and_then(|object| object.get(field))
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| {
                PullRequestError::Provider(format!(
                    "Git host response omitted {object_field}.{field}"
                ))
            })
    }
}

impl PullRequestPort for ForgejoGitHost {
    fn fetch_pull_request(
        &self,
        owner: &NonEmptyText,
        repository: &NonEmptyText,
        number: &PullRequestId,
    ) -> Result<PullRequest, PullRequestError> {
        let response = self.get_pull_request_response(owner, repository, number)?;
        let body = response
            .into_json::<Value>()
            .map_err(|error| PullRequestError::Provider(error.to_string()))?;
        self.parse_pull_request(&body)
    }

    fn fetch_pull_request_diff(
        &self,
        owner: &NonEmptyText,
        repository: &NonEmptyText,
        number: &PullRequestId,
    ) -> Result<RepositoryOperationResult, PullRequestError> {
        let url = self.diff_url(owner, repository, number);
        let response = self.get_response(&url, owner, repository)?;
        let body = response
            .into_string()
            .map_err(|error| PullRequestError::Provider(error.to_string()))?;
        Ok(RepositoryOperationResult::new(Some(0), body, String::new()))
    }

    fn publish_review_comment(
        &self,
        owner: &NonEmptyText,
        repository: &NonEmptyText,
        number: &PullRequestId,
        body: &NonEmptyText,
    ) -> Result<NonEmptyText, PullRequestError> {
        let token = self.authorization(owner, repository)?;
        let request = ureq::post(&self.comment_url(owner, repository, number));
        match token.as_deref() {
            Some(token) => request
                .set("Authorization", &format!("token {token}"))
                .send_json(json!({"body": body.as_str()})),
            None => request.send_json(json!({"body": body.as_str()})),
        }
        .map_err(|error| PullRequestError::Unavailable(error.to_string()))?;
        Ok(body.clone())
    }
}
