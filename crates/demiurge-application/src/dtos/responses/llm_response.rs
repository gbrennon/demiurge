#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LlmResponse {
    content: Option<String>,
    finish_reason: String,
}

impl LlmResponse {
    pub fn new(content: Option<String>, finish_reason: String) -> Self {
        Self {
            content,
            finish_reason,
        }
    }

    pub fn text(content: String) -> Self {
        Self::new(Some(content), "stop".to_owned())
    }

    pub fn content(&self) -> Option<&str> {
        self.content.as_deref()
    }

    pub fn finish_reason(&self) -> &str {
        &self.finish_reason
    }
}
