use demiurge_application::{LlmError, LlmPort, LlmRequest, LlmResponse};
use serde_json::{Value, json};

const CHAT_COMPLETIONS_PATH: &str = "/v1/chat/completions";

pub struct OpenAiCompatibleLlm {
    endpoint: String,
    model: String,
}

impl OpenAiCompatibleLlm {
    pub fn new(endpoint: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            endpoint: endpoint.into(),
            model: model.into(),
        }
    }

    fn completions_url(&self) -> String {
        format!(
            "{}{}",
            self.endpoint.trim_end_matches('/'),
            CHAT_COMPLETIONS_PATH
        )
    }
}

impl LlmPort for OpenAiCompatibleLlm {
    fn request_completion(&self, request: LlmRequest) -> Result<LlmResponse, LlmError> {
        let url = self.completions_url();
        let response = ureq::post(&url)
            .send_json(request_payload(
                &self.model,
                request.prompt(),
                request.continuation(),
            ))
            .map_err(|error| LlmError::Unavailable(error.to_string()))?;
        parse_response(response)
    }
}

fn request_payload(model: &str, prompt: &str, continuation: Option<&str>) -> Value {
    let messages = std::iter::once(json!({"role": "user", "content": prompt}))
        .chain(continuation.map(|content| json!({"role": "assistant", "content": content})))
        .collect::<Vec<_>>();
    json!({"model": model, "messages": messages})
}

fn parse_response(response: ureq::Response) -> Result<LlmResponse, LlmError> {
    let body = response
        .into_json::<Value>()
        .map_err(|error| LlmError::Provider(error.to_string()))?;
    let choice = body
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|choices| choices.first())
        .ok_or_else(|| LlmError::Provider("LLM response contained no choices".to_owned()))?;
    parse_choice(choice)
}

fn parse_choice(choice: &Value) -> Result<LlmResponse, LlmError> {
    let finish_reason = choice
        .get("finish_reason")
        .and_then(Value::as_str)
        .ok_or_else(|| LlmError::Provider("LLM response omitted finish_reason".to_owned()))?;
    let content = choice
        .get("message")
        .and_then(|message| message.get("content"))
        .and_then(Value::as_str)
        .map(str::to_owned);

    Ok(LlmResponse::new(content, finish_reason.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread::{self, JoinHandle};
    use tiny_http::{Response, Server};

    fn response_server(body: &'static str) -> (String, JoinHandle<()>) {
        let server = Server::http("127.0.0.1:0").expect("bind test server");
        let address = server.server_addr();
        let handle = thread::spawn(move || {
            let request = server.recv().expect("accept test request");
            request
                .respond(Response::from_string(body))
                .expect("write test response");
        });
        (format!("http://{address}"), handle)
    }

    #[test]
    fn parses_openai_compatible_completion() {
        let (endpoint, server) = response_server(
            r#"{"choices":[{"message":{"content":"review"},"finish_reason":"stop"}]}"#,
        );
        let adapter = OpenAiCompatibleLlm::new(endpoint, "test-model");

        let response = adapter
            .request_completion(LlmRequest::new("prompt".to_owned(), None))
            .expect("completion should parse");
        server.join().expect("test server should finish");

        assert_eq!(response.content(), Some("review"));
        assert_eq!(response.finish_reason(), "stop");
    }

    #[test]
    fn rejects_completion_without_choices() {
        let (endpoint, server) = response_server(r#"{}"#);
        let adapter = OpenAiCompatibleLlm::new(endpoint, "test-model");

        let error = adapter
            .request_completion(LlmRequest::new("prompt".to_owned(), None))
            .expect_err("missing choices should fail");
        server.join().expect("test server should finish");

        assert_eq!(
            error,
            LlmError::Provider("LLM response contained no choices".to_owned())
        );
    }

    #[test]
    fn includes_continuation_as_assistant_message() {
        let payload = request_payload("test-model", "prompt", Some("partial"));
        let messages = payload
            .get("messages")
            .and_then(Value::as_array)
            .expect("messages should be an array");

        assert_eq!(messages.len(), 2);
        assert_eq!(messages[1]["role"], "assistant");
        assert_eq!(messages[1]["content"], "partial");
    }
}
