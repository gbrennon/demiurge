use dtos::{DiscoverReviewCandidatesRequest, DiscoverReviewCandidatesResponse};

use crate::errors::ReviewApplicationError;

pub trait DiscoverReviewCandidatesPort {
    fn execute(
        &self,
        request: DiscoverReviewCandidatesRequest,
    ) -> Result<DiscoverReviewCandidatesResponse, ReviewApplicationError>;
}
