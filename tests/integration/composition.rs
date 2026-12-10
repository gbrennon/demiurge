mod tests {
    use std::{env, process::Command, thread};
    use tiny_http::{Response, Server};

    struct CompositionFixture;

    impl CompositionFixture {
        fn run(&self) {
            let server = Server::http("127.0.0.1:0").expect("bind test server");
            let address = server.server_addr();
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
                    "--repository",
                    "acme/demo",
                    "--pull-request",
                    "7",
                    "--title",
                    "Improve review",
                    "--diff",
                    "@@ -1 +1 @@",
                ])
                .env("DEMIURGE_LLM_ENDPOINT", format!("http://{address}"))
                .env("DEMIURGE_LLM_MODEL", "test-model")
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
