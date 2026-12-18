use ports_inbound::{
    ExecuteReviewPort, ExecuteReviewRequest, ExecuteReviewResponse, ReviewApplicationError,
};
use ports_outbound::ReviewModelPort;

use crate::review_completion::ReviewCompletion;

pub struct ExecuteReviewService {
    completion: ReviewCompletion,
}

impl ExecuteReviewService {
    pub fn new(model: Box<dyn ReviewModelPort>) -> Self {
        Self {
            completion: ReviewCompletion::new(model),
        }
    }
}

impl ExecuteReviewPort for ExecuteReviewService {
    fn execute(
        &self,
        request: ExecuteReviewRequest,
    ) -> Result<ExecuteReviewResponse, ReviewApplicationError> {
        let prompt = format!(
            "Execute review for candidate {} using plan {}.",
            request.candidate_json(),
            request.plan_json()
        );
        self.completion
            .complete(prompt)
            .map(ExecuteReviewResponse::new)
    }
}
