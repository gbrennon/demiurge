/// Finish reason returned when a review model completed generation normally.
pub const STOP_FINISH_REASON: &str = "stop";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewModelResponse {
    content: Option<String>,
    finish_reason: String,
}

impl ReviewModelResponse {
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
