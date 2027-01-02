use request_dtos::DiscoverReviewCandidatesRequest;
use response_dtos::DiscoverReviewCandidatesResponse;

use crate::errors::ReviewApplicationError;

pub trait DiscoverReviewCandidatesPort {
    fn execute(
        &self,
        request: DiscoverReviewCandidatesRequest,
    ) -> Result<DiscoverReviewCandidatesResponse, ReviewApplicationError>;
}
