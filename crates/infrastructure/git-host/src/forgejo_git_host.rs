//! Forgejo pull-request access through an injected credential provider.
//!
//! The composition root supplies a provider backed by the encrypted XDG SQLite
//! credential store. The store's encryption key comes from the external
//! `DEMIURGE_ENCRYPTION_KEY` environment variable. Credentials are resolved at
//! request time; this adapter does not accept or retain optional plaintext
//! secret values in its construction configuration.

use crate::GitHostCredentialProvider;
use aggregates::PullRequest;
use ports_outbound::{PullRequestError, PullRequestPort};
use serde_json::Value;
use value_objects::{BranchName, CommitSha, NonEmptyText, PullRequestId};

const PULL_REQUESTS_PATH: &str = "/api/v1/repos";

/// Git-host adapter for fetching pull requests from a Forgejo-compatible API.
///
/// The injected [`GitHostCredentialProvider`] is queried for the fully
/// qualified repository on each request. In the production composition, that
/// provider opens the encrypted XDG SQLite store with the key supplied through
/// `DEMIURGE_ENCRYPTION_KEY`; no plaintext secret is persisted or configured
/// on this adapter.
pub struct ForgejoGitHost {
    endpoint: String,
    credentials: Box<dyn GitHostCredentialProvider>,
}
impl ForgejoGitHost {
    /// Creates a Forgejo adapter with an endpoint and request-time credential
    /// provider.
    pub fn new(
        endpoint: impl Into<String>,
        credentials: Box<dyn GitHostCredentialProvider>,
    ) -> Self {
        Self {
            endpoint: endpoint.into(),
            credentials,
        }
    }

    fn pull_request_url(
        &self,
        owner: &NonEmptyText,
        repository: &NonEmptyText,
        number: &PullRequestId,
    ) -> String {
        format!(
            "{}/{}/{}/{}/{}/{}",
            self.endpoint.trim_end_matches('/'),
            PULL_REQUESTS_PATH.trim_matches('/'),
            owner.as_str(),
            repository.as_str(),
            "pulls",
            number.as_str()
        )
    }
}

impl PullRequestPort for ForgejoGitHost {
    fn fetch_pull_request(
        &self,
        owner: &NonEmptyText,
        repository: &NonEmptyText,
        number: &PullRequestId,
    ) -> Result<PullRequest, PullRequestError> {
        let url = self.pull_request_url(owner, repository, number);
        let repository = format!("{}/{}", owner.as_str(), repository.as_str());
        let token = self.credentials.token_for(&repository)?;
        let response = match token.as_deref() {
            Some(token) => ureq::get(&url)
                .set("Authorization", &format!("token {token}"))
                .call(),
            None => ureq::get(&url).call(),
        }
        .map_err(|error| PullRequestError::Unavailable(error.to_string()))?;
        let body = response
            .into_json::<Value>()
            .map_err(|error| PullRequestError::Provider(error.to_string()))?;
        parse_pull_request(&body)
    }
}

fn parse_pull_request(body: &Value) -> Result<PullRequest, PullRequestError> {
    let number = required_number(body, "number")?;
    let title = NonEmptyText::new(required_string(body, "title")?).map_err(|_| {
        PullRequestError::Provider("Git host response contained an invalid title".to_owned())
    })?;
    let source_branch =
        BranchName::new(required_nested_string(body, "head", "ref")?).map_err(|_| {
            PullRequestError::Provider(
                "Git host response contained an invalid source branch".to_owned(),
            )
        })?;
    let target_branch =
        BranchName::new(required_nested_string(body, "base", "ref")?).map_err(|_| {
            PullRequestError::Provider(
                "Git host response contained an invalid target branch".to_owned(),
            )
        })?;
    let head_commit =
        CommitSha::new(required_nested_string(body, "head", "sha")?).map_err(|_| {
            PullRequestError::Provider(
                "Git host response contained an invalid head commit".to_owned(),
            )
        })?;
    let id = PullRequestId::new(number.to_string()).map_err(|_| {
        PullRequestError::Provider(
            "Git host response contained an invalid pull request number".to_owned(),
        )
    })?;

    Ok(PullRequest::new(
        id,
        title,
        source_branch,
        target_branch,
        head_commit,
    ))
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
            PullRequestError::Provider(format!("Git host response omitted {object_field}.{field}"))
        })
}
