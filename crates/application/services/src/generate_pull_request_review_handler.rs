use ports_inbound::{
    CommandHandler, GeneratePullRequestReview, MessageHandlerError, PullRequestReviewGenerated,
};
use ports_outbound::{EventMessage, EventPublisher, ReviewModelPort};
use value_objects::{ReviewModelRequest, STOP_FINISH_REASON};

pub struct GeneratePullRequestReviewHandler {
    model: Box<dyn ReviewModelPort>,
    events: Box<dyn EventPublisher>,
}

impl GeneratePullRequestReviewHandler {
    pub fn new(model: Box<dyn ReviewModelPort>, events: Box<dyn EventPublisher>) -> Self {
        Self { model, events }
    }

    fn prompt(command: &GeneratePullRequestReview) -> String {
        format!(
            "Review pull request #{} in {}.\nTitle: {}\nDiff:\n{}",
            command.pull_request_number(),
            command.repository(),
            command.title(),
            command.diff(),
        )
    }

    fn completion(
        &self,
        command: &GeneratePullRequestReview,
    ) -> Result<String, MessageHandlerError> {
        let response = self
            .model
            .request_completion(ReviewModelRequest::new(Self::prompt(command), None))
            .map_err(|error| MessageHandlerError::Failed(format!("{error:?}")))?;
        if response.finish_reason() != STOP_FINISH_REASON {
            return Err(MessageHandlerError::Failed(
                "review model completion did not stop normally".to_owned(),
            ));
        }
        response.content().map(str::to_owned).ok_or_else(|| {
            MessageHandlerError::Failed("review model completion did not contain text".to_owned())
        })
    }

    fn execute(&self, command: &GeneratePullRequestReview) -> Result<(), MessageHandlerError> {
        let body = self.completion(command)?;
        let event = PullRequestReviewGenerated::new(
            command.repository().to_owned(),
            command.pull_request_number(),
            body,
        );
        self.events
            .publish(EventMessage::new(event))
            .map_err(|error| MessageHandlerError::Failed(format!("{error:?}")))
    }
}

impl CommandHandler<GeneratePullRequestReview> for GeneratePullRequestReviewHandler {
    fn handle(&self, command: &GeneratePullRequestReview) -> Result<(), MessageHandlerError> {
        self.execute(command)
    }
}
