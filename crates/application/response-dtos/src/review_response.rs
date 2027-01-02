#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewResponse {
    content: String,
}

impl ReviewResponse {
    pub fn new(content: String) -> Self {
        Self { content }
    }

    pub fn content(&self) -> &str {
        &self.content
    }
}

#[cfg(test)]
mod tests {
    use super::ReviewResponse;

    #[test]
    fn preserves_review_response_content() {
        let response = ReviewResponse::new("No blocking findings.".to_owned());

        assert_eq!(response.content(), "No blocking findings.");
    }
}
