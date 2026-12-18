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
