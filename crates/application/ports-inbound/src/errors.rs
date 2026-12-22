use ports_outbound::ReviewModelError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReviewApplicationError {
    ReviewModel(ReviewModelError),
    InvalidCompletion(String),
    Workflow(String),
}
