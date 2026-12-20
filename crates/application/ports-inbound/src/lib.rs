mod command_handler;
mod discover_review_candidates_port;
mod errors;
mod event_handler;
mod execute_review_port;
mod message_handler_error;
mod plan_review_port;
mod review_port;

pub use command_handler::CommandHandler;
pub use discover_review_candidates_port::DiscoverReviewCandidatesPort;
pub use dtos::{
    DiscoverReviewCandidatesRequest, DiscoverReviewCandidatesResponse, ExecuteReviewRequest,
    ExecuteReviewResponse, PlanReviewRequest, PlanReviewResponse, ReviewRequest, ReviewResponse,
};
pub use errors::ReviewApplicationError;
pub use event_handler::EventHandler;
pub use execute_review_port::ExecuteReviewPort;
pub use message_handler_error::MessageHandlerError;
pub use plan_review_port::PlanReviewPort;
pub use review_port::ReviewPort;

pub fn execute_review(
    port: &dyn ReviewPort,
    repository: String,
    pull_request_number: u64,
    title: String,
    diff: String,
) -> Result<String, ReviewApplicationError> {
    let request = ReviewRequest::new(repository, pull_request_number, title, diff);
    port.execute(request)
        .map(|response| response.content().to_owned())
}
