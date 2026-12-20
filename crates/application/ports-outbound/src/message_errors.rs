#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MessageDispatchError {
    BusUnavailable,
    DuplicateCommandHandler {
        message_type: &'static str,
    },
    HandlerFailed {
        message_type: &'static str,
        error: String,
    },
    NoHandler {
        message_type: &'static str,
    },
    TypeMismatch {
        expected: &'static str,
        actual: &'static str,
    },
}
