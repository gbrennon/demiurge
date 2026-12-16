mod errors;
mod review_port;

pub use dtos::{ReviewRequest, ReviewResponse};
pub use errors::ReviewApplicationError;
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
