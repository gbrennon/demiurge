use ports_outbound::{LlmError, LlmPort};
use serde_json::{Value, json};
use value_objects::{LlmRequest, LlmResponse};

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
