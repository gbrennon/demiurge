use ports_inbound::{EventHandler, MessageHandlerError, PullRequestReviewPublished};
use std::sync::mpsc::Sender;

pub struct PullRequestReviewPublishedHandler {
    results: Sender<Result<String, String>>,
}

impl PullRequestReviewPublishedHandler {
    pub fn new(results: Sender<Result<String, String>>) -> Self {
        Self { results }
    }
}

impl EventHandler<PullRequestReviewPublished> for PullRequestReviewPublishedHandler {
    fn handle(&self, event: &PullRequestReviewPublished) -> Result<(), MessageHandlerError> {
        self.results
            .send(Ok(event.body().to_owned()))
            .map_err(|error| MessageHandlerError::Failed(error.to_string()))
    }
}
