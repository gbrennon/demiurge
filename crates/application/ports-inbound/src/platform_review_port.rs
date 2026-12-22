use crate::{PlatformReviewRequest, PlatformReviewResponse, errors::ReviewApplicationError};

pub trait PlatformReviewPort {
    fn execute(
        &self,
        request: PlatformReviewRequest,
    ) -> Result<PlatformReviewResponse, ReviewApplicationError>;
}
