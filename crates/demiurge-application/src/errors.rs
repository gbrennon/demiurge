#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LlmError {
    Provider(String),
    Unavailable(String),
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReviewApplicationError {
    Llm(LlmError),
    InvalidCompletion(String),
}
