use ports_inbound::{ReviewApplicationError, ReviewPort, ReviewRequest, ReviewResponse};
use ports_outbound::ReviewModelPort;

use crate::review_completion::ReviewCompletion;

/// Coordinates review requests through the outbound review-model port.
pub struct ReviewService {
    completion: ReviewCompletion,
}

impl ReviewService {
    /// Creates a review service backed by an outbound review-model port.
    pub fn new(model: Box<dyn ReviewModelPort>) -> Self {
        Self {
            completion: ReviewCompletion::new(model),
        }
    }
}

impl ReviewPort for ReviewService {
    /// Executes a review request and returns the model's text response.
    fn execute(&self, request: ReviewRequest) -> Result<ReviewResponse, ReviewApplicationError> {
        self.completion
            .complete(request.to_prompt())
            .map(ReviewResponse::new)
    }
}
