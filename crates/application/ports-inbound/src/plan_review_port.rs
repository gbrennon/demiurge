use dtos::{PlanReviewRequest, PlanReviewResponse};

use crate::errors::ReviewApplicationError;

pub trait PlanReviewPort {
    fn execute(
        &self,
        request: PlanReviewRequest,
    ) -> Result<PlanReviewResponse, ReviewApplicationError>;
}
