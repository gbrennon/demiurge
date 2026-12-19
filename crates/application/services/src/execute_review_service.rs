use ports_inbound::{
    ExecuteReviewPort, ExecuteReviewRequest, ExecuteReviewResponse, ReviewApplicationError,
};
use ports_outbound::ReviewModelPort;
use value_objects::{ReviewModelRequest, STOP_FINISH_REASON};

pub struct ExecuteReviewService {
    model: Box<dyn ReviewModelPort>,
}

impl ExecuteReviewService {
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
        self.complete(prompt).map(ExecuteReviewResponse::new)
    }
}
