use crate::dtos::{LlmRequest, ReviewRequest, ReviewResponse, STOP_FINISH_REASON};
use crate::errors::ReviewApplicationError;
use crate::ports::inbound::ReviewPort;
use crate::ports::outbound::LlmPort;

/// Coordinates review requests through the outbound LLM port.
pub struct ReviewService {
    llm: Box<dyn LlmPort>,
}

impl ReviewService {
    /// Creates a review service backed by an outbound LLM port.
    pub fn new(llm: Box<dyn LlmPort>) -> Self {
        Self { llm }
    }
}

impl ReviewPort for ReviewService {
    /// Executes a review request and returns the provider's text response.
    fn execute(&self, request: ReviewRequest) -> Result<ReviewResponse, ReviewApplicationError> {
        let llm_request = LlmRequest::new(request.to_prompt(), None);
        let completion = self
            .llm
            .request_completion(llm_request)
            .map_err(ReviewApplicationError::Llm)?;

        // A stop reason is required because truncated or interrupted completions
        // must not be published as complete reviews.
        match completion.finish_reason() {
            STOP_FINISH_REASON => {}
            _ => {
                return Err(ReviewApplicationError::InvalidCompletion(
                    "LLM completion did not stop normally".to_owned(),
                ));
            }
        }

        let content = completion.content().ok_or_else(|| {
            ReviewApplicationError::InvalidCompletion(
                "LLM completion did not contain text".to_owned(),
            )
        })?;
        Ok(ReviewResponse::new(content.to_owned()))
    }
}
