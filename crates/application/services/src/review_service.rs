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
}

impl ReviewPort for ReviewService {
    /// Executes a review request and returns the model's text response.
    fn execute(&self, request: ReviewRequest) -> Result<ReviewResponse, ReviewApplicationError> {
        let review_model_request = ReviewModelRequest::new(request.to_prompt(), None);
        let completion = self
            .model
            .request_completion(review_model_request)
            .map_err(ReviewApplicationError::ReviewModel)?;

        // A stop reason is required because truncated or interrupted completions
        // must not be published as complete reviews.
        match completion.finish_reason() {
            STOP_FINISH_REASON => Ok(()),
            _ => Err(ReviewApplicationError::InvalidCompletion(
                "Review model completion did not stop normally".to_owned(),
            )),
        }?;

        let content = completion.content().ok_or_else(|| {
            ReviewApplicationError::InvalidCompletion(
                "Review model completion did not contain text".to_owned(),
            )
        })?;
        Ok(ReviewResponse::new(content.to_owned()))
    }
}
