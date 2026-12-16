use crate::errors::LlmError;
use value_objects::{LlmRequest, LlmResponse};

pub trait LlmPort {
    fn request_completion(&self, request: LlmRequest) -> Result<LlmResponse, LlmError>;
}
