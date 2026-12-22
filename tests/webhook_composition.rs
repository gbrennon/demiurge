mod tests {
    use std::io::{Read, Write};
    use std::net::{Shutdown, TcpListener, TcpStream};
    use std::process::Command;
    use std::thread;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    use hmac::{Hmac, Mac};
    use sha2::Sha256;
    use tempfile::TempDir;
    use tiny_http::{Response, Server};

    type HmacSha256 = Hmac<Sha256>;

    struct WebhookCompositionFixture {
        directory: TempDir,
        config_path: std::path::PathBuf,
        encryption_key: String,
        daemon_address: String,
        forgejo_server: Server,
    }

    impl WebhookCompositionFixture {
        fn setup() -> Self {
            let directory = TempDir::new().expect("temporary directory");
            let config_path = directory.path().join("settings.toml");
            let forgejo_server = Server::http("127.0.0.1:0").expect("bind Forgejo server");
            let forgejo_address = forgejo_server.server_addr();
            let daemon_address = free_address();
            let encryption_key = format!(
                "webhook-composition-{}",
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .expect("clock")
                    .as_nanos()
            );
            std::fs::write(
                &config_path,
                format!(
                    "[llm]\nendpoint = \"http://{forgejo_address}\"\nmodel = \"test-model\"\n\n[git_host]\nendpoint = \"http://{forgejo_address}\"\n\n[daemon]\nbind = \"{daemon_address}\"\npath = \"/hooks/forgejo\"\n\n[[repositories]]\nname = \"acme/demo\"\n"
                ),
            )
            .expect("settings write");
            Self {
                directory,
                config_path,
                encryption_key,
                daemon_address,
                forgejo_server,
            }
        }

        fn serve_forgejo(server: Server) {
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
                ("/api/v1/repos/acme/demo/issues/7/comments", "{}"),
            ];
            for (path, body) in responses {
                let mut request = server.recv().expect("Forgejo request");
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

        fn run(self) {
            let daemon_address = self.daemon_address;
            let config_path = self.config_path;
            let encryption_key = self.encryption_key;
            let directory = self.directory;
            let server_thread = thread::spawn(move || Self::serve_forgejo(self.forgejo_server));
            let mut child = Command::new(env!("CARGO_BIN_EXE_demiurge"))
                .args([
                    "daemon",
                    "--config",
                    config_path.to_str().expect("config path"),
                ])
                .env("DEMIURGE_ENCRYPTION_KEY", encryption_key)
                .env("DEMIURGE_WEBHOOK_SECRET", "webhook-secret")
                .env("XDG_CONFIG_HOME", directory.path())
                .spawn()
                .expect("launch demiurge daemon");
            let body = r#"{"action":"opened","number":7,"repository":{"full_name":"acme/demo"}}"#;
            let first_response = send_webhook(&daemon_address, body, "delivery-1");
            server_thread.join().expect("Forgejo server should finish");
            let duplicate_response = send_webhook(&daemon_address, body, "delivery-1");
            child.kill().expect("daemon should terminate");
            child.wait().expect("daemon should exit");
            assert!(first_response.starts_with("HTTP/1.1 200"));
            assert!(duplicate_response.starts_with("HTTP/1.1 204"));
        }
    }

    fn free_address() -> String {
        let listener = TcpListener::bind("127.0.0.1:0").expect("reserve daemon port");
        let address = listener.local_addr().expect("daemon address");
        drop(listener);
        address.to_string()
    }

    fn send_webhook(address: &str, body: &str, delivery: &str) -> String {
        let mut mac = HmacSha256::new_from_slice(b"webhook-secret").expect("HMAC key");
        mac.update(body.as_bytes());
        let signature = hex::encode(mac.finalize().into_bytes());
        let request = format!(
            "POST /hooks/forgejo HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\nX-Gitea-Event: pull_request\r\nX-Gitea-Delivery: {delivery}\r\nX-Gitea-Signature: {signature}\r\n\r\n{body}",
            body.len()
        );
        let mut stream = connect_with_retry(address);
        stream.write_all(request.as_bytes()).expect("webhook write");
        stream
            .shutdown(Shutdown::Write)
            .expect("webhook half-close");
        let mut response = String::new();
        stream
            .read_to_string(&mut response)
            .expect("webhook response");
        response
    }

    fn connect_with_retry(address: &str) -> TcpStream {
        for _ in 0..100 {
            if let Ok(stream) = TcpStream::connect(address) {
                return stream;
            }
            thread::sleep(Duration::from_millis(10));
        }
        panic!("daemon did not start")
    }

    #[test]
    fn daemon_reviews_configured_webhook_once_and_deduplicates_delivery() {
        WebhookCompositionFixture::setup().run();
    }
}
