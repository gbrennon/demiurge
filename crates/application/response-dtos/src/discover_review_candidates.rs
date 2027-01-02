#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoverReviewCandidatesResponse {
    candidates_json: String,
}

impl DiscoverReviewCandidatesResponse {
    pub fn new(candidates_json: String) -> Self {
        Self { candidates_json }
    }

    pub fn candidates_json(&self) -> &str {
        &self.candidates_json
    }
}

#[cfg(test)]
mod tests {
    use super::DiscoverReviewCandidatesResponse;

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
