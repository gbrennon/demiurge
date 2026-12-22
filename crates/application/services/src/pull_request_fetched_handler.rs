use ports_inbound::{
    EventHandler, GeneratePullRequestReview, MessageHandlerError, PullRequestFetched,
};
use ports_outbound::{CommandMessage, CommandSender};

pub struct PullRequestFetchedHandler {
    commands: Box<dyn CommandSender>,
}

impl PullRequestFetchedHandler {
    pub fn new(commands: Box<dyn CommandSender>) -> Self {
        Self { commands }
    }
}

impl EventHandler<PullRequestFetched> for PullRequestFetchedHandler {
    fn handle(&self, event: &PullRequestFetched) -> Result<(), MessageHandlerError> {
        let command = GeneratePullRequestReview::new(
            event.repository().to_owned(),
            event.pull_request_number(),
            event.title().to_owned(),
            event.diff().to_owned(),
        );
        self.commands
            .send(CommandMessage::new(command))
            .map_err(|error| MessageHandlerError::Failed(format!("{error:?}")))
    }
}
