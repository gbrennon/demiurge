use ports_inbound::{
    PlanReviewPort, PlanReviewRequest, PlanReviewResponse, ReviewApplicationError,
};
use ports_outbound::ReviewModelPort;
use value_objects::{ReviewModelRequest, STOP_FINISH_REASON};

pub struct PlanReviewService {
    model: Box<dyn ReviewModelPort>,
}

impl PlanReviewService {
    pub fn new(model: Box<dyn ReviewModelPort>) -> Self {
        Self { model }
    }

    fn complete(&self, prompt: String) -> Result<String, ReviewApplicationError> {
        let completion = self
            .model
            .request_completion(ReviewModelRequest::new(prompt, None))
            .map_err(ReviewApplicationError::ReviewModel)?;

        (completion.finish_reason() == STOP_FINISH_REASON)
            .then_some(())
            .ok_or_else(|| {
                ReviewApplicationError::InvalidCompletion(
                    "Review model completion did not stop normally".to_owned(),
                )
            })?;

        completion.content().map(str::to_owned).ok_or_else(|| {
            ReviewApplicationError::InvalidCompletion(
                "Review model completion did not contain text".to_owned(),
            )
        })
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
        self.complete(prompt).map(PlanReviewResponse::new)
    }
}
