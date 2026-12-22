mod tests {
    use aggregates::PullRequest;
    use git_host::{ForgejoGitHost, GitHostCredentialProvider};
    use ports_outbound::{PullRequestError, PullRequestPort};
    use std::io::Read;
    use std::sync::{Arc, Mutex};
    use std::thread::{self, JoinHandle};
    use tiny_http::{Response, Server};
    use value_objects::{BranchName, CommitSha, NonEmptyText, PullRequestId};

    #[derive(Clone)]
    struct IntegrationFixture {
        calls: Arc<Mutex<Vec<String>>>,
        result: Result<Option<String>, PullRequestError>,
    }

    impl IntegrationFixture {
        fn credential_provider(result: Result<Option<String>, PullRequestError>) -> Self {
            Self {
                calls: Arc::new(Mutex::new(Vec::new())),
                result,
            }
        }

        fn calls(&self) -> Vec<String> {
            self.calls.lock().expect("calls lock").clone()
        }

        fn request_server(
            body: &'static str,
        ) -> (String, JoinHandle<(String, Option<String>, String)>) {
            let server = Server::http("127.0.0.1:0").expect("bind test server");
            let address = server.server_addr();
            let handle = thread::spawn(move || {
                let mut request = server.recv().expect("accept test request");
                let path = request.url().to_owned();
                let authorization = request
                    .headers()
                    .iter()
                    .find(|header| header.field.equiv("Authorization"))
                    .map(|header| header.value.as_str().to_owned());
                let mut request_body = String::new();
                request
                    .as_reader()
                    .read_to_string(&mut request_body)
                    .expect("read test request");
                request
                    .respond(Response::from_string(body))
                    .expect("write test response");
                (path, authorization, request_body)
            });
            (format!("http://{address}"), handle)
        }

        fn response_server(body: &'static str) -> (String, JoinHandle<(String, Option<String>)>) {
            let server = Server::http("127.0.0.1:0").expect("bind test server");
            let address = server.server_addr();
            let handle = thread::spawn(move || {
                let request = server.recv().expect("accept test request");
                let path = request.url().to_owned();
                let authorization = request
                    .headers()
                    .iter()
                    .find(|header| header.field.equiv("Authorization"))
                    .map(|header| header.value.as_str().to_owned());
                request
                    .respond(Response::from_string(body))
                    .expect("write test response");
                (path, authorization)
            });
            (format!("http://{address}"), handle)
        }
    }

    fn request_parts() -> (NonEmptyText, NonEmptyText, PullRequestId) {
        (
            NonEmptyText::new("acme").expect("valid owner"),
            NonEmptyText::new("demo").expect("valid repository"),
            PullRequestId::new("7").expect("valid pull request"),
        )
    }

    impl GitHostCredentialProvider for IntegrationFixture {
        fn token_for(&self, repository: &str) -> Result<Option<String>, PullRequestError> {
            self.calls
                .lock()
                .expect("calls lock")
                .push(repository.to_owned());
            self.result.clone()
        }
    }

    #[test]
    fn resolves_repository_token_and_sends_authorization_header() {
        let (endpoint, server) = IntegrationFixture::response_server(
            r#"{"number":7,"title":"Improve review","head":{"sha":"abc123","ref":"feature/reviews"},"base":{"ref":"main"}}"#,
        );
        let provider = IntegrationFixture::credential_provider(Ok(Some("secret-token".to_owned())));
        let provider_handle = provider.clone();
        let adapter = ForgejoGitHost::new(endpoint, Box::new(provider));

        let (owner, repository, number) = request_parts();
        adapter
            .fetch_pull_request(&owner, &repository, &number)
            .expect("pull request should parse");
        let (path, authorization) = server.join().expect("test server should finish");

        assert_eq!(provider_handle.calls(), vec!["acme/demo"]);
        assert_eq!(path, "/api/v1/repos/acme/demo/pulls/7");
        assert_eq!(authorization.as_deref(), Some("token secret-token"));
    }

    #[test]
    fn returns_provider_error_without_making_http_request() {
        let provider = IntegrationFixture::credential_provider(Err(PullRequestError::Provider(
            "credential lookup failed".to_owned(),
        )));
        let provider_handle = provider.clone();
        let adapter = ForgejoGitHost::new("http://127.0.0.1:9", Box::new(provider));

        let (owner, repository, number) = request_parts();
        let error = adapter
            .fetch_pull_request(&owner, &repository, &number)
            .expect_err("provider error should stop request");

        assert_eq!(
            error,
            PullRequestError::Provider("credential lookup failed".to_owned())
        );
        assert_eq!(provider_handle.calls(), vec!["acme/demo"]);
    }

    #[test]
    fn fetches_pull_request_without_authorization_when_provider_has_no_token() {
        let (endpoint, server) = IntegrationFixture::response_server(
            r#"{"number":7,"title":"Improve review","head":{"sha":"abc123","ref":"feature/reviews"},"base":{"ref":"main"}}"#,
        );
        let provider = IntegrationFixture::credential_provider(Ok(None));
        let provider_handle = provider.clone();
        let adapter = ForgejoGitHost::new(endpoint, Box::new(provider));

        let (owner, repository, number) = request_parts();
        let pull_request = adapter
            .fetch_pull_request(&owner, &repository, &number)
            .expect("pull request should parse");
        let (path, authorization) = server.join().expect("test server should finish");

        assert_eq!(provider_handle.calls(), vec!["acme/demo"]);
        assert_eq!(path, "/api/v1/repos/acme/demo/pulls/7");
        assert_eq!(authorization, None);
        assert_eq!(
            pull_request,
            PullRequest::new(
                PullRequestId::new("7").expect("valid pull request"),
                NonEmptyText::new("Improve review").expect("valid title"),
                BranchName::new("feature/reviews").expect("valid source branch"),
                BranchName::new("main").expect("valid target branch"),
                CommitSha::new("abc123").expect("valid commit"),
            )
        );
    }

    #[test]
    fn rejects_pull_request_without_head_sha() {
        let (endpoint, server) = IntegrationFixture::response_server(
            r#"{"number":7,"title":"Improve review","head":{"ref":"feature/reviews"},"base":{"ref":"main"}}"#,
        );
        let adapter = ForgejoGitHost::new(
            endpoint,
            Box::new(IntegrationFixture::credential_provider(Ok(None))),
        );

        let (owner, repository, number) = request_parts();
        let error = adapter
            .fetch_pull_request(&owner, &repository, &number)
            .expect_err("missing head sha should fail");
        let (path, _) = server.join().expect("test server should finish");
        assert_eq!(path, "/api/v1/repos/acme/demo/pulls/7");

        assert_eq!(
            error,
            PullRequestError::Provider("Git host response omitted head.sha".to_owned())
        );
    }

    #[test]
    fn fetches_pull_request_diff_with_authorization() {
        let (endpoint, server) = IntegrationFixture::response_server("@@ -1 +1 @@");
        let adapter = ForgejoGitHost::new(
            endpoint,
            Box::new(IntegrationFixture::credential_provider(Ok(Some(
                "secret-token".to_owned(),
            )))),
        );

        let (owner, repository, number) = request_parts();
        let diff = adapter
            .fetch_pull_request_diff(&owner, &repository, &number)
            .expect("diff should parse");
        let (path, authorization) = server.join().expect("test server should finish");

        assert_eq!(path, "/api/v1/repos/acme/demo/pulls/7.diff");
        assert_eq!(authorization.as_deref(), Some("token secret-token"));
        assert_eq!(diff.stdout(), "@@ -1 +1 @@");
    }

    #[test]
    fn publishes_review_comment_as_issue_comment() {
        let (endpoint, server) = IntegrationFixture::request_server(r#"{}"#);
        let adapter = ForgejoGitHost::new(
            endpoint,
            Box::new(IntegrationFixture::credential_provider(Ok(Some(
                "secret-token".to_owned(),
            )))),
        );

        let (owner, repository, number) = request_parts();
        let body = NonEmptyText::new("No blocking findings.").expect("valid body");
        adapter
            .publish_review_comment(&owner, &repository, &number, &body)
            .expect("comment should publish");
        let (path, authorization, request_body) = server.join().expect("test server should finish");

        assert_eq!(path, "/api/v1/repos/acme/demo/issues/7/comments");
        assert_eq!(authorization.as_deref(), Some("token secret-token"));
        assert_eq!(request_body, r#"{"body":"No blocking findings."}"#);
    }
}
