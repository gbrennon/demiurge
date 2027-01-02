use request_dtos::ExecuteReviewRequest;
use response_dtos::ExecuteReviewResponse;

use crate::errors::ReviewApplicationError;

pub trait ExecuteReviewPort {
    fn execute(
        &self,
        request: ExecuteReviewRequest,
    ) -> Result<ExecuteReviewResponse, ReviewApplicationError>;
}
