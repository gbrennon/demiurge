#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecuteReviewResponse {
    review_json: String,
}

impl ExecuteReviewResponse {
    pub fn new(review_json: String) -> Self {
        Self { review_json }
    }

    pub fn review_json(&self) -> &str {
        &self.review_json
    }
}

#[cfg(test)]
mod tests {
    use super::ExecuteReviewResponse;

    #[test]
    fn preserves_review_execution_response_payload() {
        let response = ExecuteReviewResponse::new(r#"{"verdict":"commented"}"#.to_owned());

        assert_eq!(response.review_json(), r#"{"verdict":"commented"}"#);
    }
}
