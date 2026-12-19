#[cfg(test)]
mod tests {
    use dtos::{DiscoverReviewCandidatesRequest, DiscoverReviewCandidatesResponse};

    #[test]
    fn preserves_candidate_discovery_request_payloads() {
        let request = DiscoverReviewCandidatesRequest::new(
            "gbrennon/demiurge".to_owned(),
            r#"{"include_drafts":false}"#.to_owned(),
        );

        assert_eq!(request.repository(), "gbrennon/demiurge");
        assert_eq!(request.criteria_json(), r#"{"include_drafts":false}"#);
    }

    #[test]
    fn preserves_candidate_discovery_response_payload() {
        let response = DiscoverReviewCandidatesResponse::new(
            r#"[{"number":45,"head_commit":"abc123"}]"#.to_owned(),
        );

        assert_eq!(
            response.candidates_json(),
            r#"[{"number":45,"head_commit":"abc123"}]"#
        );
    }
}
