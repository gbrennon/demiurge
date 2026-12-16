use crate::errors::ReviewApplicationError;
use dtos::{ReviewRequest, ReviewResponse};

pub trait ReviewPort {
    fn execute(&self, request: ReviewRequest) -> Result<ReviewResponse, ReviewApplicationError>;
}
