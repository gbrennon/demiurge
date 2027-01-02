#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecuteReviewRequest {
    candidate_json: String,
    plan_json: String,
}

impl ExecuteReviewRequest {
    pub fn new(candidate_json: String, plan_json: String) -> Self {
        Self {
            candidate_json,
            plan_json,
        }
    }

    pub fn candidate_json(&self) -> &str {
        &self.candidate_json
    }

    pub fn plan_json(&self) -> &str {
        &self.plan_json
    }
}

#[cfg(test)]
mod tests {
    use super::ExecuteReviewRequest;

    #[test]
    fn preserves_review_execution_request_payloads() {
        let request = ExecuteReviewRequest::new(
            r#"{"number":45}"#.to_owned(),
            r#"{"agents":["architect"]}"#.to_owned(),
        );

        assert_eq!(request.candidate_json(), r#"{"number":45}"#);
        assert_eq!(request.plan_json(), r#"{"agents":["architect"]}"#);
    }
}
