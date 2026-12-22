use ports_inbound::{
    EventHandler, MessageHandlerError, PublishPullRequestReview, PullRequestReviewGenerated,
};
use ports_outbound::{CommandMessage, CommandSender};

pub struct PullRequestReviewGeneratedHandler {
    commands: Box<dyn CommandSender>,
}

impl PullRequestReviewGeneratedHandler {
    pub fn new(commands: Box<dyn CommandSender>) -> Self {
        Self { commands }
    }
}

impl EventHandler<PullRequestReviewGenerated> for PullRequestReviewGeneratedHandler {
    fn handle(&self, event: &PullRequestReviewGenerated) -> Result<(), MessageHandlerError> {
        let command = PublishPullRequestReview::new(
            event.repository().to_owned(),
            event.pull_request_number(),
            event.body().to_owned(),
        );
        self.commands
            .send(CommandMessage::new(command))
            .map_err(|error| MessageHandlerError::Failed(format!("{error:?}")))
    }
}
