#[cfg(test)]
mod tests {
    use dtos::{PlanReviewRequest, PlanReviewResponse};

    #[test]
    fn preserves_review_plan_request_payloads() {
        let request = PlanReviewRequest::new(
            r#"{"number":45}"#.to_owned(),
            r#"{"severity":"high"}"#.to_owned(),
        );

        assert_eq!(request.candidate_json(), r#"{"number":45}"#);
        assert_eq!(request.policy_json(), r#"{"severity":"high"}"#);
    }

    #[test]
    fn preserves_review_plan_response_payload() {
        let response = PlanReviewResponse::new(r#"{"agents":["architect"]}"#.to_owned());

        assert_eq!(response.plan_json(), r#"{"agents":["architect"]}"#);
    }
}
