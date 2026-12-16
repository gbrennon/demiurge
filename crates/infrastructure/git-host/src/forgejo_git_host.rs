//! Forgejo pull-request access through an injected credential provider.
//!
//! The composition root supplies a provider backed by the encrypted XDG SQLite
//! credential store. The store's encryption key comes from the external
//! `DEMIURGE_ENCRYPTION_KEY` environment variable. Credentials are resolved at
//! request time; this adapter does not accept or retain optional plaintext
//! secret values in its construction configuration.

use crate::GitHostCredentialProvider;
use entities::GitPullRequest;
use ports_outbound::{GitHostError, GitHostPort};
use serde_json::Value;
use value_objects::{NonEmptyText, PullRequestId};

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

impl GitHostPort for ForgejoGitHost {
    fn fetch_pull_request(
        &self,
        owner: &NonEmptyText,
        repository: &NonEmptyText,
        number: &PullRequestId,
    ) -> Result<GitPullRequest, GitHostError> {
        let url = self.pull_request_url(owner, repository, number);
        let repository = format!("{}/{}", owner.as_str(), repository.as_str());
        let token = self.credentials.token_for(&repository)?;
        let response = match token.as_deref() {
            Some(token) => ureq::get(&url)
                .set("Authorization", &format!("token {token}"))
                .call(),
            None => ureq::get(&url).call(),
        }
        .map_err(|error| GitHostError::Unavailable(error.to_string()))?;
        let body = response
            .into_json::<Value>()
            .map_err(|error| GitHostError::Provider(error.to_string()))?;
        parse_pull_request(&body)
    }
}

fn parse_pull_request(body: &Value) -> Result<GitPullRequest, GitHostError> {
    let number = required_number(body, "number")?;
    let title = required_string(body, "title")?;
    let html_url = required_string(body, "html_url")?;
    let head_sha = required_nested_string(body, "head", "sha")?;

    Ok(GitPullRequest::new(
        number,
        title,
        optional_string(body, "body"),
        html_url,
        head_sha,
    ))
}

fn required_number(body: &Value, field: &str) -> Result<u64, GitHostError> {
    body.get(field)
        .and_then(Value::as_u64)
        .ok_or_else(|| GitHostError::Provider(format!("Git host response omitted {field}")))
}

fn required_string(body: &Value, field: &str) -> Result<String, GitHostError> {
    optional_string(body, field)
        .ok_or_else(|| GitHostError::Provider(format!("Git host response omitted {field}")))
}

fn optional_string(body: &Value, field: &str) -> Option<String> {
    body.get(field).and_then(Value::as_str).map(str::to_owned)
}

fn required_nested_string(
    body: &Value,
    object_field: &str,
    field: &str,
) -> Result<String, GitHostError> {
    body.get(object_field)
        .and_then(|object| object.get(field))
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| {
            GitHostError::Provider(format!("Git host response omitted {object_field}.{field}"))
        })
}
