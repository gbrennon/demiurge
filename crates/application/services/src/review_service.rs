use crate::webhook_review_service::ReviewExecutor;
use ports_inbound::{ReviewApplicationError, ReviewPort, ReviewRequest, ReviewResponse};
use ports_outbound::ReviewModelPort;
use value_objects::{ReviewModelRequest, STOP_FINISH_REASON};

/// Coordinates review requests through the outbound review-model port.
pub struct ReviewService {
    model: Box<dyn ReviewModelPort>,
}

impl ReviewService {
    /// Creates a review service backed by an outbound review-model port.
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

impl ReviewExecutor for ReviewService {
    fn execute_review(
        &self,
        request: ReviewRequest,
    ) -> Result<ReviewResponse, ReviewApplicationError> {
        self.complete(request.to_prompt()).map(ReviewResponse::new)
    }
}

impl ReviewPort for ReviewService {
    /// Executes a review request and returns the model's text response.
    fn execute(&self, request: ReviewRequest) -> Result<ReviewResponse, ReviewApplicationError> {
        self.execute_review(request)
    }
}
