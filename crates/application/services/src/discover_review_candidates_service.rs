use ports_inbound::{
    DiscoverReviewCandidatesPort, DiscoverReviewCandidatesRequest,
    DiscoverReviewCandidatesResponse, ReviewApplicationError,
};
use ports_outbound::ReviewModelPort;

use crate::review_completion::ReviewCompletion;

pub struct DiscoverReviewCandidatesService {
    completion: ReviewCompletion,
}

impl DiscoverReviewCandidatesService {
    pub fn new(model: Box<dyn ReviewModelPort>) -> Self {
        Self {
            completion: ReviewCompletion::new(model),
        }
    }
}

impl DiscoverReviewCandidatesPort for DiscoverReviewCandidatesService {
    fn execute(
        &self,
        request: DiscoverReviewCandidatesRequest,
    ) -> Result<DiscoverReviewCandidatesResponse, ReviewApplicationError> {
        let prompt = format!(
            "Discover review candidates in repository {} using criteria {}.",
            request.repository(),
            request.criteria_json()
        );
        self.completion
            .complete(prompt)
            .map(DiscoverReviewCandidatesResponse::new)
    }
}
