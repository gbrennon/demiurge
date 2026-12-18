use ports_outbound::{ReviewModelError, ReviewModelPort};
use serde_json::{Value, json};
use value_objects::{ReviewModelRequest, ReviewModelResponse};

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

impl ReviewModelPort for OpenAiCompatibleLlm {
    fn request_completion(
        &self,
        request: ReviewModelRequest,
    ) -> Result<ReviewModelResponse, ReviewModelError> {
        let url = self.completions_url();
        let response = ureq::post(&url)
            .send_json(self.request_payload(&request))
            .map_err(|error| ReviewModelError::Unavailable(error.to_string()))?;
        Self::parse_response(response)
    }
}

impl OpenAiCompatibleLlm {
    fn request_payload(&self, request: &ReviewModelRequest) -> Value {
        let messages = std::iter::once(json!({"role": "user", "content": request.prompt()}))
            .chain(
                request
                    .continuation()
                    .map(|content| json!({"role": "assistant", "content": content})),
            )
            .collect::<Vec<_>>();
        json!({"model": self.model, "messages": messages})
    }

    fn parse_response(response: ureq::Response) -> Result<ReviewModelResponse, ReviewModelError> {
        let body = response
            .into_json::<Value>()
            .map_err(|error| ReviewModelError::Provider(error.to_string()))?;
        let choice = body
            .get("choices")
            .and_then(Value::as_array)
            .and_then(|choices| choices.first())
            .ok_or_else(|| {
                ReviewModelError::Provider("LLM response contained no choices".to_owned())
            })?;
        Self::parse_choice(choice)
    }

    fn parse_choice(choice: &Value) -> Result<ReviewModelResponse, ReviewModelError> {
        let finish_reason = choice
            .get("finish_reason")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                ReviewModelError::Provider("LLM response omitted finish_reason".to_owned())
            })?;
        let content = choice
            .get("message")
            .and_then(|message| message.get("content"))
            .and_then(Value::as_str)
            .map(str::to_owned);

        Ok(ReviewModelResponse::new(content, finish_reason.to_owned()))
    }
}
