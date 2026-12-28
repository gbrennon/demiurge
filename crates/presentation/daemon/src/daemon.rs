use std::io;

use hmac::{Hmac, Mac};
use ports_inbound::{WebhookReviewPort, WebhookReviewStatus, execute_webhook_review};
use serde::Deserialize;
use sha2::Sha256;
use tiny_http::{Header, Response, Server, StatusCode};

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Deserialize)]
struct WebhookPayload {
    action: String,
    number: u64,
    repository: RepositoryPayload,
}

#[derive(Debug, Deserialize)]
struct RepositoryPayload {
    full_name: String,
}

pub struct Daemon<'a> {
    port: &'a dyn WebhookReviewPort,
    path: String,
    secret: String,
}

impl<'a> Daemon<'a> {
    pub fn new(port: &'a dyn WebhookReviewPort, path: String, secret: String) -> Self {
        Self { port, path, secret }
    }

    pub fn run(&self, bind: &str) -> io::Result<()> {
        let server = Server::http(bind).map_err(io::Error::other)?;
        for mut request in server.incoming_requests() {
            let mut body = Vec::new();
            let result = request.as_reader().read_to_end(&mut body);
            let outcome = match result {
                Ok(_) => self.process_request(
                    request.method().as_str(),
                    request.url(),
                    request.headers(),
                    &body,
                ),
                Err(error) => Outcome::error(500, error.to_string()),
            };
            let response = Response::from_data(outcome.body)
                .with_status_code(StatusCode(outcome.status))
                .with_header(Header::from_bytes(b"Connection", b"close").expect("valid header"));
            if let Err(error) = request.respond(response) {
                eprintln!("webhook response failed: {error}");
            }
        }
        Ok(())
    }

    fn process_request(
        &self,
        method: &str,
        path: &str,
        headers: &[tiny_http::Header],
        body: &[u8],
    ) -> Outcome {
        if let Err(outcome) = validate_route(method, path, &self.path) {
            return outcome;
        }
        let (delivery_id, event, signature) = match request_metadata(headers) {
            Ok(metadata) => metadata,
            Err(outcome) => return outcome,
        };
        if !valid_signature(&self.secret, signature, body) {
            return Outcome::unauthorized();
        }
        if event != "pull_request" {
            return Outcome::ignored();
        }
        let payload = match parse_payload(body) {
            Ok(payload) => payload,
            Err(outcome) => return outcome,
        };
        self.dispatch(delivery_id, payload)
    }

    fn dispatch(&self, delivery_id: String, payload: WebhookPayload) -> Outcome {
        match execute_webhook_review(
            self.port,
            delivery_id,
            payload.action,
            payload.repository.full_name,
            payload.number,
        ) {
            Ok(response) => match response.status() {
                WebhookReviewStatus::Ignored => Outcome::ignored(),
                WebhookReviewStatus::Reviewed => Outcome::empty(200),
            },
            Err(error) => Outcome::error(500, format!("review failed: {error:?}")),
        }
    }
}

fn validate_route(method: &str, path: &str, configured_path: &str) -> Result<(), Outcome> {
    if method != "POST" {
        return Err(Outcome::error(405, "method not allowed"));
    }
    if path != configured_path {
        return Err(Outcome::error(404, "not found"));
    }
    Ok(())
}

fn request_metadata(headers: &[tiny_http::Header]) -> Result<(String, &str, &str), Outcome> {
    if !has_header(headers, "Content-Type", "application/json") {
        return Err(Outcome::error(400, "content type must be application/json"));
    }
    let event = header_value_alias(headers, "X-Gitea-Event", "X-Forgejo-Event")
        .ok_or_else(|| Outcome::error(400, "event header is required"))?;
    let delivery_id = header_value_alias(headers, "X-Gitea-Delivery", "X-Forgejo-Delivery")
        .filter(|value| !value.is_empty())
        .ok_or_else(|| Outcome::error(400, "delivery id is required"))?
        .to_owned();
    let signature = header_value_alias(headers, "X-Gitea-Signature", "X-Forgejo-Signature")
        .ok_or_else(Outcome::unauthorized)?;
    Ok((delivery_id, event, signature))
}

fn parse_payload(body: &[u8]) -> Result<WebhookPayload, Outcome> {
    match serde_json::from_slice::<WebhookPayload>(body) {
        Ok(payload) if !payload.action.is_empty() && !payload.repository.full_name.is_empty() => {
            Ok(payload)
        }
        _ => Err(Outcome::error(400, "invalid webhook payload")),
    }
}

struct Outcome {
    status: u16,
    body: Vec<u8>,
}

impl Outcome {
    fn empty(status: u16) -> Self {
        Self {
            status,
            body: Vec::new(),
        }
    }

    fn ignored() -> Self {
        Self::empty(204)
    }

    fn unauthorized() -> Self {
        Self::error(401, "invalid signature")
    }

    fn error(status: u16, message: impl Into<String>) -> Self {
        Self {
            status,
            body: message.into().into_bytes(),
        }
    }
}

fn header_value<'a>(headers: &'a [tiny_http::Header], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|header| header.field.as_str().as_str().eq_ignore_ascii_case(name))
        .map(|header| header.value.as_str())
}

fn has_header(headers: &[tiny_http::Header], name: &str, expected: &str) -> bool {
    header_value(headers, name).is_some_and(|value| value == expected)
}

fn header_value_alias<'a>(
    headers: &'a [tiny_http::Header],
    canonical: &str,
    alias: &str,
) -> Option<&'a str> {
    header_value(headers, canonical).or_else(|| header_value(headers, alias))
}

fn valid_signature(secret: &str, signature: &str, body: &[u8]) -> bool {
    if signature.is_empty()
        || !signature
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return false;
    }
    let Ok(expected) = hex::decode(signature) else {
        return false;
    };
    let Ok(mut mac) = HmacSha256::new_from_slice(secret.as_bytes()) else {
        return false;
    };
    mac.update(body);
    mac.verify_slice(&expected).is_ok()
}
