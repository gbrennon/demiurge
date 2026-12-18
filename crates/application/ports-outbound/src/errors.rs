#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReviewModelError {
    Provider(String),
    Unavailable(String),
    Cancelled,
}
