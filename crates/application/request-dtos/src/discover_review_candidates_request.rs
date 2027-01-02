#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoverReviewCandidatesRequest {
    repository: String,
    criteria_json: String,
}

impl DiscoverReviewCandidatesRequest {
    pub fn new(repository: String, criteria_json: String) -> Self {
        Self {
            repository,
            criteria_json,
        }
    }

    pub fn repository(&self) -> &str {
        &self.repository
    }

    pub fn criteria_json(&self) -> &str {
        &self.criteria_json
    }
}

#[cfg(test)]
mod tests {
    use super::DiscoverReviewCandidatesRequest;

    #[test]
    fn preserves_candidate_discovery_request_payloads() {
        let request = DiscoverReviewCandidatesRequest::new(
            "gbrennon/demiurge".to_owned(),
            r#"{"include_drafts":false}"#.to_owned(),
        );

        assert_eq!(request.repository(), "gbrennon/demiurge");
        assert_eq!(request.criteria_json(), r#"{"include_drafts":false}"#);
    }
}
