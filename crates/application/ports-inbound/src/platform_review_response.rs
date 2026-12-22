pub struct PlatformReviewResponse {
    content: String,
}

impl PlatformReviewResponse {
    pub fn new(content: String) -> Self {
        Self { content }
    }

    pub fn content(&self) -> &str {
        &self.content
    }
}
