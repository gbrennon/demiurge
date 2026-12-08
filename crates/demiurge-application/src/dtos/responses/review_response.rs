#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewResponse {
    content: String,
}

impl ReviewResponse {
    pub(crate) fn new(content: String) -> Self {
        Self { content }
    }

    pub fn content(&self) -> &str {
        &self.content
    }
}
