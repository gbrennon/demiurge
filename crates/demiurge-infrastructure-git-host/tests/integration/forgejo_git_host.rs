mod tests {
    use demiurge_application::{GitHostError, GitHostPort};
    use demiurge_infrastructure_git_host::ForgejoGitHost;
    use std::thread::{self, JoinHandle};
    use tiny_http::{Response, Server};

    struct IntegrationFixture;

    impl IntegrationFixture {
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
    }

    #[test]
    fn fetches_pull_request_from_forgejo_api() {
        let (endpoint, server) = IntegrationFixture::response_server(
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
        let (endpoint, server) = IntegrationFixture::response_server(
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
