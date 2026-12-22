mod tests {
    use std::{
        env,
        io::Read,
        process::Command,
        thread,
        time::{SystemTime, UNIX_EPOCH},
    };
    use tempfile::TempDir;
    use tiny_http::{Response, Server};

    struct PlatformCompositionFixture;

    impl PlatformCompositionFixture {
        fn setup(&self) -> (TempDir, std::path::PathBuf, String, Server) {
            let directory = TempDir::new().expect("temporary directory");
            let config_path = directory.path().join("settings.toml");
            let key = format!(
                "platform-composition-{}",
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .expect("clock")
                    .as_nanos()
            );
            let server = Server::http("127.0.0.1:0").expect("bind test server");
            let address = server.server_addr();
            std::fs::write(
                &config_path,
                format!(
                    "[llm]\nendpoint = \"http://{address}\"\nmodel = \"test-model\"\n\n[git_host]\nendpoint = \"http://{address}\"\n"
                ),
            )
            .expect("settings write");
            (directory, config_path, key, server)
        }

        fn serve(&self, server: Server) {
            let responses = [
                (
                    "/api/v1/repos/acme/demo/pulls/7",
                    r#"{"number":7,"title":"Improve review","head":{"sha":"abc123","ref":"feature/review"},"base":{"ref":"main"}}"#,
                ),
                ("/api/v1/repos/acme/demo/pulls/7.diff", "@@ -1 +1 @@"),
                (
                    "/v1/chat/completions",
                    r#"{"choices":[{"message":{"content":"No blocking findings."},"finish_reason":"stop"}]}"#,
                ),
                ("/api/v1/repos/acme/demo/issues/7/comments", r#"{}"#),
            ];
            for (path, body) in responses {
                let mut request = server.recv().expect("platform request");
                assert_eq!(request.url(), path);
                let mut request_body = String::new();
                request
                    .as_reader()
                    .read_to_string(&mut request_body)
                    .expect("read request");
                if path.ends_with("comments") {
                    assert_eq!(request_body, r#"{"body":"No blocking findings."}"#);
                }
                request
                    .respond(Response::from_string(body))
                    .expect("respond");
            }
        }

        fn run(&self) {
            let (directory, config_path, key, server) = self.setup();
            let server_thread = thread::spawn(move || PlatformCompositionFixture.serve(server));
            let output = Command::new(env!("CARGO_BIN_EXE_demiurge"))
                .args([
                    "platform-review",
                    "--config",
                    config_path.to_str().expect("config path"),
                    "--repository",
                    "acme/demo",
                    "--pull-request",
                    "7",
                ])
                .env("DEMIURGE_ENCRYPTION_KEY", key)
                .env("XDG_CONFIG_HOME", directory.path())
                .output()
                .expect("launch demiurge binary");
            server_thread.join().expect("server should finish");
            assert!(output.status.success(), "platform review failed");
            assert_eq!(
                String::from_utf8_lossy(&output.stdout).trim(),
                "No blocking findings."
            );
        }
    }

    #[test]
    fn composition_reviews_and_publishes_a_platform_pull_request() {
        PlatformCompositionFixture.run();
    }
}
