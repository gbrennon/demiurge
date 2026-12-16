#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LlmRequest {
    prompt: String,
    continuation: Option<String>,
}

impl LlmRequest {
    pub fn new(prompt: String, continuation: Option<String>) -> Self {
        Self {
            prompt,
            continuation,
        }
    }

    pub fn prompt(&self) -> &str {
        &self.prompt
    }

    pub fn continuation(&self) -> Option<&str> {
        self.continuation.as_deref()
    }
}
