#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LlmError {
    Provider(String),
    Unavailable(String),
    Cancelled,
}
