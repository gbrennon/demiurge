use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use hmac::{Hmac, Mac};
use sha2::Sha256;
use tempfile::TempDir;
use tiny_http::{Response, Server, StatusCode};

type HmacSha256 = Hmac<Sha256>;

const WEBHOOK_SECRET: &str = "webhook-test-secret";
const WEBHOOK_PATH: &str = "/webhooks/forgejo";
const REPOSITORY: &str = "acme/demo";

struct ForgejoFixture {
    endpoint: String,
    calls: Arc<Mutex<Vec<String>>>,
    stop: Arc<AtomicBool>,
    server: Option<JoinHandle<()>>,
}

impl ForgejoFixture {
    fn start() -> Self {
        let server = Server::http("127.0.0.1:0").expect("bind fake Forgejo server");
        let endpoint = format!("http://{}", server.server_addr());
        let calls = Arc::new(Mutex::new(Vec::new()));
        let recorded_calls = Arc::clone(&calls);
        let stop = Arc::new(AtomicBool::new(false));
        let server_stop = Arc::clone(&stop);
        let server = thread::spawn(move || {
            let mut request_count = 0;
            while request_count < 4 {
                let mut request = match server.recv_timeout(Duration::from_millis(50)) {
                    Ok(Some(request)) => request,
                    Ok(None) | Err(_) => {
                        if server_stop.load(Ordering::Relaxed) {
                            return;
                        }
                        continue;
                    }
                };
                let path = request.url().to_owned();
                recorded_calls
                    .lock()
                    .expect("calls lock")
                    .push(path.clone());
                let mut body = String::new();
                request
                    .as_reader()
                    .read_to_string(&mut body)
                    .expect("read Forgejo request");
                let response = match path.as_str() {
                    "/api/v1/repos/acme/demo/pulls/7" => Response::from_string(
                        r#"{"number":7,"title":"Improve review","head":{"sha":"abc123","ref":"feature/reviews"},"base":{"ref":"main"}}"#,
                    ),
                    "/api/v1/repos/acme/demo/pulls/7.diff" => {
                        Response::from_string("@@ -1 +1 @@\n-old\n+new\n")
                    }
                    "/v1/chat/completions" => Response::from_string(
                        r#"{"choices":[{"finish_reason":"stop","message":{"content":"No blocking findings."}}]}"#,
                    ),
                    "/api/v1/repos/acme/demo/issues/7/comments" => Response::from_string("{}"),
                    _ => Response::from_string("unexpected path").with_status_code(StatusCode(404)),
                };
                request
                    .respond(response)
                    .expect("respond from fake Forgejo");
                request_count += 1;
            }
        });
        Self {
            endpoint,
            calls,
            stop,
            server: Some(server),
        }
    }

    fn calls(&self) -> Vec<String> {
        self.calls.lock().expect("calls lock").clone()
    }
}

impl Drop for ForgejoFixture {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(server) = self.server.take() {
            let _ = server.join();
        }
    }
}

fn reserve_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("reserve daemon port");
    listener.local_addr().expect("daemon address").port()
}

fn write_settings(directory: &Path, forgejo_endpoint: &str, daemon_bind: &str) -> PathBuf {
    let path = directory.join("settings.toml");
    let contents = format!(
        r#"[llm]
endpoint = "{forgejo_endpoint}"
model = "fixture-model"

[git_host]
endpoint = "{forgejo_endpoint}"

[daemon]
bind = "{daemon_bind}"
path = "{WEBHOOK_PATH}"

[[repositories]]
name = "{REPOSITORY}"
"#
    );
    std::fs::write(&path, contents).expect("write temporary settings");
    path
}

fn daemon_binary() -> PathBuf {
    let workspace_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let target_directory = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| workspace_root.join("target"));
    let target_directory = if target_directory.is_absolute() {
        target_directory
    } else {
        workspace_root.join(target_directory)
    };
    let binary = target_directory.join("debug").join("demiurge");
    assert!(
        binary.is_file(),
        "demiurge binary is required at {}; build the workspace before running this integration test",
        binary.display()
    );
    binary
}

fn signed_webhook_body() -> String {
    r#"{"action":"opened","number":7,"repository":{"full_name":"acme/demo"}}"#.to_owned()
}

struct DaemonGuard(std::process::Child);

impl DaemonGuard {
    fn new(child: std::process::Child) -> Self {
        Self(child)
    }
}

impl Drop for DaemonGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn send_webhook(port: u16, delivery_id: &str, body: &str) -> u16 {
    let mut mac = HmacSha256::new_from_slice(WEBHOOK_SECRET.as_bytes()).expect("valid HMAC key");
    mac.update(body.as_bytes());
    let signature = hex::encode(mac.finalize().into_bytes());
    let request = format!(
        "POST {WEBHOOK_PATH} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nX-Gitea-Event: pull_request\r\nX-Gitea-Delivery: {delivery_id}\r\nX-Gitea-Signature: {signature}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );

    for _ in 0..100 {
        match TcpStream::connect(("127.0.0.1", port)) {
            Ok(mut stream) => {
                stream
                    .write_all(request.as_bytes())
                    .expect("write webhook request");
                let mut response = String::new();
                stream
                    .read_to_string(&mut response)
                    .expect("read webhook response");
                return response
                    .lines()
                    .next()
                    .and_then(|line| line.split_whitespace().nth(1))
                    .and_then(|status| status.parse().ok())
                    .expect("HTTP status in daemon response");
            }
            Err(_) => thread::sleep(Duration::from_millis(50)),
        }
    }
    panic!("daemon did not accept a webhook connection");
}

#[test]
fn signed_webhook_reviews_configured_repository_and_deduplicates_delivery() {
    let temporary = TempDir::new().expect("create temporary test directory");
    let forgejo = ForgejoFixture::start();
    let daemon_port = reserve_port();
    let settings = write_settings(
        temporary.path(),
        &forgejo.endpoint,
        &format!("127.0.0.1:{daemon_port}"),
    );

    let child = std::process::Command::new(daemon_binary())
        .args([
            "--config",
            settings.to_str().expect("settings path"),
            "daemon",
        ])
        .env("DEMIURGE_WEBHOOK_SECRET", WEBHOOK_SECRET)
        .env("DEMIURGE_ENCRYPTION_KEY", "integration-test-encryption-key")
        .env("XDG_CONFIG_HOME", temporary.path())
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("start demiurge daemon");
    let _child = DaemonGuard::new(child);

    let body = signed_webhook_body();
    let first_status = send_webhook(daemon_port, "delivery-1", &body);
    assert_eq!(first_status, 200);
    let duplicate_status = send_webhook(daemon_port, "delivery-1", &body);
    assert_eq!(duplicate_status, 204);

    assert_eq!(
        forgejo.calls(),
        [
            "/api/v1/repos/acme/demo/pulls/7",
            "/api/v1/repos/acme/demo/pulls/7.diff",
            "/v1/chat/completions",
            "/api/v1/repos/acme/demo/issues/7/comments",
        ]
    );
}
