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
