use ports_inbound::{
    CommandHandler, MessageHandlerError, PublishPullRequestReview, PullRequestReviewPublished,
};
use ports_outbound::{EventMessage, EventPublisher, PullRequestPort};
use value_objects::{NonEmptyText, PullRequestId};

pub struct PublishPullRequestReviewHandler {
    git_host: Box<dyn PullRequestPort>,
    events: Box<dyn EventPublisher>,
}

impl PublishPullRequestReviewHandler {
    pub fn new(git_host: Box<dyn PullRequestPort>, events: Box<dyn EventPublisher>) -> Self {
        Self { git_host, events }
    }

    fn parse_request(
        &self,
        command: &PublishPullRequestReview,
    ) -> Result<(NonEmptyText, NonEmptyText, PullRequestId, NonEmptyText), MessageHandlerError>
    {
        let (owner, repository) = Self::parse_repository(command.repository())?;
        let number = Self::parse_number(command.pull_request_number())?;
        let body = Self::parse_body(command.body())?;
        Ok((owner, repository, number, body))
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

    fn parse_body(body: &str) -> Result<NonEmptyText, MessageHandlerError> {
        NonEmptyText::new(body.to_owned()).map_err(Self::failed)
    }

    fn execute(&self, command: &PublishPullRequestReview) -> Result<(), MessageHandlerError> {
        let (owner, repository, number, body) = self.parse_request(command)?;
        self.git_host
            .publish_review_comment(&owner, &repository, &number, &body)
            .map_err(Self::failed)?;
        let event = PullRequestReviewPublished::new(
            command.repository().to_owned(),
            command.pull_request_number(),
            command.body().to_owned(),
        );
        self.events
            .publish(EventMessage::new(event))
            .map_err(Self::failed)
    }

    fn failed(message: impl std::fmt::Debug) -> MessageHandlerError {
        MessageHandlerError::Failed(format!("{message:?}"))
    }
}

impl CommandHandler<PublishPullRequestReview> for PublishPullRequestReviewHandler {
    fn handle(&self, command: &PublishPullRequestReview) -> Result<(), MessageHandlerError> {
        self.execute(command)
    }
}
