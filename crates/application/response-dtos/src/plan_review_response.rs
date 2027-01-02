#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanReviewResponse {
    plan_json: String,
}

impl PlanReviewResponse {
    pub fn new(plan_json: String) -> Self {
        Self { plan_json }
    }

    pub fn plan_json(&self) -> &str {
        &self.plan_json
    }
}

#[cfg(test)]
mod tests {
    use super::PlanReviewResponse;

    #[test]
    fn preserves_review_plan_response_payload() {
        let response = PlanReviewResponse::new(r#"{"agents":["architect"]}"#.to_owned());

        assert_eq!(response.plan_json(), r#"{"agents":["architect"]}"#);
    }
}
