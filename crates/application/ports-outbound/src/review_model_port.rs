use crate::errors::ReviewModelError;
use value_objects::{ReviewModelRequest, ReviewModelResponse};

pub trait ReviewModelPort {
    fn request_completion(
        &self,
        request: ReviewModelRequest,
    ) -> Result<ReviewModelResponse, ReviewModelError>;
}
