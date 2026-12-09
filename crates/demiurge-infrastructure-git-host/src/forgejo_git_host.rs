use demiurge_application::{GitHostError, GitHostPort, GitPullRequest};
use serde_json::Value;

const PULL_REQUESTS_PATH: &str = "/api/v1/repos";

pub struct ForgejoGitHost {
    endpoint: String,
    token: Option<String>,
}

impl ForgejoGitHost {
    pub fn new(endpoint: impl Into<String>, token: Option<String>) -> Self {
        Self {
            endpoint: endpoint.into(),
            token,
        }
    }

    fn pull_request_url(&self, owner: &str, repository: &str, number: u64) -> String {
        format!(
            "{}/{}/{}/{}/{}/{}",
            self.endpoint.trim_end_matches('/'),
            PULL_REQUESTS_PATH.trim_matches('/'),
            owner,
            repository,
            "pulls",
            number
        )
    }
}

impl GitHostPort for ForgejoGitHost {
    fn fetch_pull_request(
        &self,
        owner: &str,
        repository: &str,
        number: u64,
    ) -> Result<GitPullRequest, GitHostError> {
        let url = self.pull_request_url(owner, repository, number);
        let response = match self.token.as_deref() {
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread::{self, JoinHandle};
    use tiny_http::{Response, Server};

    fn response_server(body: &'static str) -> (String, JoinHandle<String>) {
        let server = Server::http("127.0.0.1:0").expect("bind test server");
        let address = server.server_addr();
        let handle = thread::spawn(move || {
            let request = server.recv().expect("accept test request");
            let path = request.url().to_owned();
            request
                .respond(Response::from_string(body))
                .expect("write test response");
            path
        });
        (format!("http://{address}"), handle)
    }

    #[test]
    fn fetches_pull_request_from_forgejo_api() {
        let (endpoint, server) = response_server(
            r#"{"number":7,"title":"Improve review","body":"Details","html_url":"https://codeberg.org/acme/demo/pulls/7","head":{"sha":"abc123"}}"#,
        );
        let adapter = ForgejoGitHost::new(endpoint, None);

        let pull_request = adapter
            .fetch_pull_request("acme", "demo", 7)
            .expect("pull request should parse");
        let path = server.join().expect("test server should finish");
        assert_eq!(path, "/api/v1/repos/acme/demo/pulls/7");

        assert_eq!(pull_request.number(), 7);
        assert_eq!(pull_request.title(), "Improve review");
        assert_eq!(pull_request.body(), Some("Details"));
        assert_eq!(pull_request.head_sha(), "abc123");
    }

    #[test]
    fn rejects_pull_request_without_head_sha() {
        let (endpoint, server) = response_server(
            r#"{"number":7,"title":"Improve review","html_url":"https://codeberg.org/acme/demo/pulls/7"}"#,
        );
        let adapter = ForgejoGitHost::new(endpoint, None);

        let error = adapter
            .fetch_pull_request("acme", "demo", 7)
            .expect_err("missing head sha should fail");
        let path = server.join().expect("test server should finish");
        assert_eq!(path, "/api/v1/repos/acme/demo/pulls/7");

        assert_eq!(
            error,
            GitHostError::Provider("Git host response omitted head.sha".to_owned())
        );
    }
}
