use crate::errors::ReviewApplicationError;
use request_dtos::ReviewRequest;
use response_dtos::ReviewResponse;

pub trait ReviewPort {
    fn execute(&self, request: ReviewRequest) -> Result<ReviewResponse, ReviewApplicationError>;
}
