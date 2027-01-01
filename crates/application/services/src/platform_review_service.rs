use ports_inbound::{
    PlatformReviewPort, PlatformReviewRequest, PlatformReviewResponse, ReviewApplicationError,
    ReviewPullRequest,
};
use ports_outbound::{CommandMessage, CommandSender};
use std::sync::mpsc::Receiver;

pub struct PlatformReviewService {
    commands: Box<dyn CommandSender>,
    results: Receiver<Result<String, String>>,
}

impl PlatformReviewService {
    pub fn new(
        commands: Box<dyn CommandSender>,
        results: Receiver<Result<String, String>>,
    ) -> Self {
        Self { commands, results }
    }

}

impl PlatformReviewPort for PlatformReviewService {
    fn execute(
        &self,
        request: PlatformReviewRequest,
    ) -> Result<PlatformReviewResponse, ReviewApplicationError> {
        self.commands
            .send(CommandMessage::new(ReviewPullRequest::new(
                request.repository().to_owned(),
                request.pull_request_number(),
            )))
            .map_err(|error| ReviewApplicationError::Workflow(format!("{error:?}")))?;
        self.results
            .recv()
            .map_err(|error| ReviewApplicationError::Workflow(error.to_string()))?
            .map(PlatformReviewResponse::new)
            .map_err(ReviewApplicationError::Workflow)
    }
}
