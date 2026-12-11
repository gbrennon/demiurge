mod tests {
    use std::{
        env,
        process::Command,
        thread,
        time::{SystemTime, UNIX_EPOCH},
    };
    use tempfile::TempDir;
    use tiny_http::{Response, Server};

    struct CompositionFixture;

    impl CompositionFixture {
        fn run(&self) {
            let temporary_directory = TempDir::new().expect("temporary directory");
            let config_path = temporary_directory.path().join("settings.toml");
            let encryption_key = format!(
                "composition-test-{}",
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .expect("system clock")
                    .as_nanos()
            );
            let server = Server::http("127.0.0.1:0").expect("bind test server");
            let address = server.server_addr();
            std::fs::write(
                &config_path,
                format!(
                    r#"
[llm]
endpoint = "http://{address}"
model = "test-model"

[git_host]
endpoint = "https://codeberg.org"
"#
                ),
            )
            .expect("settings write");
            let server_thread = thread::spawn(move || {
                let request = server.recv().expect("receive completion request");
                assert_eq!(request.url(), "/v1/chat/completions");
                request
                    .respond(Response::from_string(
                        r#"{"choices":[{"message":{"content":"approved"},"finish_reason":"stop"}]}"#,
                    ))
                    .expect("respond with completion");
            });
            let output = Command::new(env!("CARGO_BIN_EXE_demiurge"))
                .args([
                    "review",
                    "--config",
                    config_path.to_str().expect("config path"),
                    "--repository",
                    "acme/demo",
                    "--pull-request",
                    "7",
                    "--title",
                    "Improve review",
                    "--diff",
                    "@@ -1 +1 @@",
                ])
                .env("DEMIURGE_ENCRYPTION_KEY", encryption_key)
                .env("XDG_CONFIG_HOME", temporary_directory.path())
                .output()
                .expect("launch demiurge binary");
            server_thread.join().expect("server should finish");

            assert!(
                output.status.success(),
                "demiurge exited unsuccessfully: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "approved");
        }
    }

    #[test]
    fn composition_routes_review_requests_to_real_binary() {
        CompositionFixture.run();
    }
}
