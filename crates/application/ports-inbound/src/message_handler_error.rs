#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MessageHandlerError {
    Failed(String),
}
