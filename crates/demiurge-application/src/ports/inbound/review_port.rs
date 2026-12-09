use crate::dtos::{ReviewRequest, ReviewResponse};
use crate::errors::ReviewApplicationError;

pub trait ReviewPort {
    fn execute(&self, request: ReviewRequest) -> Result<ReviewResponse, ReviewApplicationError>;
}
