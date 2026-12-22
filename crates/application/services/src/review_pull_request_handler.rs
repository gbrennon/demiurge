use ports_inbound::{CommandHandler, MessageHandlerError, PullRequestFetched, ReviewPullRequest};
use ports_outbound::{EventMessage, EventPublisher, PullRequestPort};
use value_objects::{NonEmptyText, PullRequestId};

pub struct ReviewPullRequestHandler {
    git_host: Box<dyn PullRequestPort>,
    events: Box<dyn EventPublisher>,
}

impl ReviewPullRequestHandler {
    pub fn new(git_host: Box<dyn PullRequestPort>, events: Box<dyn EventPublisher>) -> Self {
        Self { git_host, events }
    }

    fn parse_request(
        &self,
        command: &ReviewPullRequest,
    ) -> Result<(NonEmptyText, NonEmptyText, PullRequestId), MessageHandlerError> {
        let (owner, repository) = Self::parse_repository(command.repository())?;
        let number = Self::parse_number(command.pull_request_number())?;
        Ok((owner, repository, number))
    }

    fn parse_repository(
        repository: &str,
    ) -> Result<(NonEmptyText, NonEmptyText), MessageHandlerError> {
        let (owner, name) = repository
            .split_once('/')
            .ok_or_else(|| Self::failed("repository must use owner/name format"))?;
        let owner = NonEmptyText::new(owner.to_owned()).map_err(Self::failed)?;
        let name = NonEmptyText::new(name.to_owned()).map_err(Self::failed)?;
        Ok((owner, name))
    }

    fn parse_number(number: u64) -> Result<PullRequestId, MessageHandlerError> {
        PullRequestId::new(number.to_string()).map_err(Self::failed)
    }

    fn publish_fetched(
        &self,
        command: &ReviewPullRequest,
        title: String,
        diff: String,
    ) -> Result<(), MessageHandlerError> {
        let event = PullRequestFetched::new(
            command.repository().to_owned(),
            command.pull_request_number(),
            title,
            diff,
        );
        self.events
            .publish(EventMessage::new(event))
            .map_err(Self::failed)
    }

    fn execute(&self, command: &ReviewPullRequest) -> Result<(), MessageHandlerError> {
        let (owner, repository, number) = self.parse_request(command)?;
        let pull_request = self
            .git_host
            .fetch_pull_request(&owner, &repository, &number)
            .map_err(Self::failed)?;
        let diff = self
            .git_host
            .fetch_pull_request_diff(&owner, &repository, &number)
            .map_err(Self::failed)?;
        self.publish_fetched(
            command,
            pull_request.title().as_str().to_owned(),
            diff.stdout().to_owned(),
        )
    }

    fn failed(message: impl std::fmt::Debug) -> MessageHandlerError {
        MessageHandlerError::Failed(format!("{message:?}"))
    }
}

impl CommandHandler<ReviewPullRequest> for ReviewPullRequestHandler {
    fn handle(&self, command: &ReviewPullRequest) -> Result<(), MessageHandlerError> {
        self.execute(command)
    }
}
