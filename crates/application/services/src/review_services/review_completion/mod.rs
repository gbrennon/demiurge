mod discover_review_candidates_service;
mod execute_review_service;
mod plan_review_service;
mod review_service;

pub use discover_review_candidates_service::DiscoverReviewCandidatesService;
pub use execute_review_service::ExecuteReviewService;
pub use plan_review_service::PlanReviewService;
pub use review_service::ReviewService;

use ports_inbound::ReviewApplicationError;
use ports_outbound::ReviewModelPort;
use value_objects::{ReviewModelRequest, STOP_FINISH_REASON};

struct ReviewCompletion {
    model: Box<dyn ReviewModelPort>,
}

impl ReviewCompletion {
    fn new(model: Box<dyn ReviewModelPort>) -> Self {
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
