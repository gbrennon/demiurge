#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VcsError {
    Unavailable(String),
    Provider(String),
}
