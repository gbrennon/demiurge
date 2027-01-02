use request_dtos::PlanReviewRequest;
use response_dtos::PlanReviewResponse;

use crate::errors::ReviewApplicationError;

pub trait PlanReviewPort {
    fn execute(
        &self,
        request: PlanReviewRequest,
    ) -> Result<PlanReviewResponse, ReviewApplicationError>;
}
