use ports_inbound::{
    PlanReviewPort, PlanReviewRequest, PlanReviewResponse, ReviewApplicationError,
};
use ports_outbound::ReviewModelPort;

use crate::review_completion::ReviewCompletion;

pub struct PlanReviewService {
    completion: ReviewCompletion,
}

impl PlanReviewService {
    pub fn new(model: Box<dyn ReviewModelPort>) -> Self {
        Self {
            completion: ReviewCompletion::new(model),
        }
    }
}

impl PlanReviewPort for PlanReviewService {
    fn execute(
        &self,
        request: PlanReviewRequest,
    ) -> Result<PlanReviewResponse, ReviewApplicationError> {
        let prompt = format!(
            "Plan a review for candidate {} under policy {}.",
            request.candidate_json(),
            request.policy_json()
        );
        self.completion
            .complete(prompt)
            .map(PlanReviewResponse::new)
    }
}
