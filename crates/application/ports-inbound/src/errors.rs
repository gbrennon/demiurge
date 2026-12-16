use ports_outbound::LlmError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReviewApplicationError {
    Llm(LlmError),
    InvalidCompletion(String),
}
