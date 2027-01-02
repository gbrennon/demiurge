#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanReviewRequest {
    candidate_json: String,
    policy_json: String,
}

impl PlanReviewRequest {
    pub fn new(candidate_json: String, policy_json: String) -> Self {
        Self {
            candidate_json,
            policy_json,
        }
    }

    pub fn candidate_json(&self) -> &str {
        &self.candidate_json
    }

    pub fn policy_json(&self) -> &str {
        &self.policy_json
    }
}

#[cfg(test)]
mod tests {
    use super::PlanReviewRequest;

    #[test]
    fn preserves_review_plan_request_payloads() {
        let request = PlanReviewRequest::new(
            r#"{"number":45}"#.to_owned(),
            r#"{"severity":"high"}"#.to_owned(),
        );

        assert_eq!(request.candidate_json(), r#"{"number":45}"#);
        assert_eq!(request.policy_json(), r#"{"severity":"high"}"#);
    }
}
