use crate::dtos::{LlmRequest, LlmResponse};
use crate::errors::LlmError;

pub trait LlmPort {
    fn request_completion(&self, request: LlmRequest) -> Result<LlmResponse, LlmError>;
}
