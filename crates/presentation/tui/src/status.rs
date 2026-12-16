#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TuiStatus {
    Idle,
    Submitted,
    Response(String),
    Error(String),
}
