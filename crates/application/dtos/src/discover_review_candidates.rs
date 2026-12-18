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
