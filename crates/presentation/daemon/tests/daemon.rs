mod tests {
    use std::io::{Read, Write};
    use std::net::{Shutdown, TcpListener, TcpStream};
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::Duration;

    use daemon::Daemon;
    use hmac::{Hmac, Mac};
    use ports_inbound::{
        ReviewApplicationError, WebhookReviewPort, WebhookReviewRequest, WebhookReviewResponse,
        WebhookReviewStatus,
    };
    use sha2::Sha256;

    type HmacSha256 = Hmac<Sha256>;

    struct RecordingWebhookPort {
        requests: Mutex<Vec<WebhookReviewRequest>>,
    }

    impl RecordingWebhookPort {
        fn new() -> Self {
            Self {
                requests: Mutex::new(Vec::new()),
            }
        }
    }

    impl WebhookReviewPort for RecordingWebhookPort {
        fn execute(
            &self,
            request: WebhookReviewRequest,
        ) -> Result<WebhookReviewResponse, ReviewApplicationError> {
            let status = if request.action() == "opened" {
                WebhookReviewStatus::Reviewed
            } else {
                WebhookReviewStatus::Ignored
            };
            self.requests.lock().expect("request lock").push(request);
            Ok(WebhookReviewResponse::new(status))
        }
    }

    fn start_server(port: Arc<RecordingWebhookPort>) -> (u16, thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("reserve port");
        let port_number = listener.local_addr().expect("local address").port();
        drop(listener);
        let handle = thread::spawn(move || {
            let daemon = Daemon::new(
                port.as_ref(),
                "/hooks/forgejo".to_owned(),
                "secret".to_owned(),
            );
            daemon
                .run(&format!("127.0.0.1:{port_number}"))
                .expect("daemon should run");
        });
        (port_number, handle)
    }

    fn send_request(port: u16, request: String) -> String {
        let mut stream = connect_with_retry(port);
        stream
            .write_all(request.as_bytes())
            .expect("request should write");
        stream
            .shutdown(Shutdown::Write)
            .expect("request half-close should succeed");
        let mut response = String::new();
        stream
            .read_to_string(&mut response)
            .expect("response should read");
        response
    }

    fn connect_with_retry(port: u16) -> TcpStream {
        for _ in 0..50 {
            if let Ok(stream) = TcpStream::connect(("127.0.0.1", port)) {
                return stream;
            }
            thread::sleep(Duration::from_millis(10));
        }
        panic!("daemon did not start")
    }

    fn signed_request(path: &str, body: &str, event: &str, method: &str) -> String {
        let mut mac = HmacSha256::new_from_slice(b"secret").expect("HMAC key");
        mac.update(body.as_bytes());
        let signature = hex::encode(mac.finalize().into_bytes());
        format!(
            "{method} {path} HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\nX-Gitea-Event: {event}\r\nX-Gitea-Delivery: delivery-1\r\nX-Gitea-Signature: {signature}\r\n\r\n{body}",
            body.len()
        )
    }

    fn valid_body(action: &str) -> &'static str {
        if action == "opened" {
            r#"{"action":"opened","number":7,"repository":{"full_name":"acme/demo"}}"#
        } else {
            r#"{"action":"closed","number":7,"repository":{"full_name":"acme/demo"}}"#
        }
    }

    #[test]
    fn dispatches_valid_signed_payload() {
        let port = Arc::new(RecordingWebhookPort::new());
        let (port_number, _server) = start_server(Arc::clone(&port));
        let response = send_request(
            port_number,
            signed_request(
                "/hooks/forgejo",
                valid_body("opened"),
                "pull_request",
                "POST",
            ),
        );

        assert!(response.starts_with("HTTP/1.1 200"));
        let requests = port.requests.lock().expect("request lock");
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].repository(), "acme/demo");
        assert_eq!(requests[0].pull_request_number(), 7);
    }

    #[test]
    fn rejects_invalid_signature_before_dispatch() {
        let port = Arc::new(RecordingWebhookPort::new());
        let (port_number, _server) = start_server(Arc::clone(&port));
        let request = signed_request(
            "/hooks/forgejo",
            valid_body("opened"),
            "pull_request",
            "POST",
        )
        .replace("X-Gitea-Signature: ", "X-Gitea-Signature: 00");

        let response = send_request(port_number, request);

        assert!(response.starts_with("HTTP/1.1 401"));
        assert!(port.requests.lock().expect("request lock").is_empty());
    }

    #[test]
    fn rejects_unsigned_unsupported_event_before_acknowledging() {
        let port = Arc::new(RecordingWebhookPort::new());
        let (port_number, _server) = start_server(Arc::clone(&port));
        let request = format!(
            "POST /hooks/forgejo HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\nX-Gitea-Event: push\r\nX-Gitea-Delivery: delivery-unsigned\r\n\r\n{}",
            valid_body("opened").len(),
            valid_body("opened"),
        );

        let response = send_request(port_number, request);

        assert!(response.starts_with("HTTP/1.1 401"));
        assert!(port.requests.lock().expect("request lock").is_empty());
    }

    #[test]
    fn rejects_uppercase_hex_signature() {
        let port = Arc::new(RecordingWebhookPort::new());
        let (port_number, _server) = start_server(Arc::clone(&port));
        let request = signed_request(
            "/hooks/forgejo",
            valid_body("opened"),
            "pull_request",
            "POST",
        );
        let uppercase = request
            .lines()
            .find(|line| line.starts_with("X-Gitea-Signature: "))
            .expect("signature header")
            .to_ascii_uppercase();
        let request = request.replacen(
            request
                .lines()
                .find(|line| line.starts_with("X-Gitea-Signature: "))
                .expect("signature header"),
            &uppercase,
            1,
        );

        let response = send_request(port_number, request);

        assert!(response.starts_with("HTTP/1.1 401"));
        assert!(port.requests.lock().expect("request lock").is_empty());
    }

    #[test]
    fn accepts_forgejo_header_aliases() {
        let port = Arc::new(RecordingWebhookPort::new());
        let (port_number, _server) = start_server(Arc::clone(&port));
        let request = signed_request(
            "/hooks/forgejo",
            valid_body("opened"),
            "pull_request",
            "POST",
        )
        .replace("X-Gitea-Event:", "X-Forgejo-Event:")
        .replace("X-Gitea-Delivery:", "X-Forgejo-Delivery:")
        .replace("X-Gitea-Signature:", "X-Forgejo-Signature:");

        let response = send_request(port_number, request);

        assert!(response.starts_with("HTTP/1.1 200"));
        assert_eq!(port.requests.lock().expect("request lock").len(), 1);
    }

    #[test]
    fn rejects_malformed_payload() {
        let port = Arc::new(RecordingWebhookPort::new());
        let (port_number, _server) = start_server(Arc::clone(&port));

        let response = send_request(
            port_number,
            signed_request("/hooks/forgejo", "not-json", "pull_request", "POST"),
        );

        assert!(response.starts_with("HTTP/1.1 400"));
        assert!(port.requests.lock().expect("request lock").is_empty());
    }

    #[test]
    fn acknowledges_unsupported_action_without_review() {
        let port = Arc::new(RecordingWebhookPort::new());
        let (port_number, _server) = start_server(Arc::clone(&port));

        let response = send_request(
            port_number,
            signed_request(
                "/hooks/forgejo",
                valid_body("closed"),
                "pull_request",
                "POST",
            ),
        );

        assert!(response.starts_with("HTTP/1.1 204"));
        assert_eq!(port.requests.lock().expect("request lock").len(), 1);
    }

    #[test]
    fn enforces_configured_path_and_post_method() {
        let port = Arc::new(RecordingWebhookPort::new());
        let (port_number, _server) = start_server(Arc::clone(&port));

        let wrong_path = send_request(
            port_number,
            signed_request("/wrong", valid_body("opened"), "pull_request", "POST"),
        );
        let wrong_method = send_request(
            port_number,
            signed_request(
                "/hooks/forgejo",
                valid_body("opened"),
                "pull_request",
                "GET",
            ),
        );

        assert!(wrong_path.starts_with("HTTP/1.1 404"));
        assert!(wrong_method.starts_with("HTTP/1.1 405"));
    }
}
