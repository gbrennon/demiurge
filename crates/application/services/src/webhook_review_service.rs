use ports_inbound::{
    PlatformReviewPort, PlatformReviewRequest, ReviewApplicationError, WebhookReviewPort,
    WebhookReviewRequest, WebhookReviewResponse, WebhookReviewStatus,
};
use ports_outbound::{WebhookStateError, WebhookStatePort};
use value_objects::{NonEmptyText, RepositoryPath, WebhookDeliveryClaim, WebhookRepositoryStatus};

pub struct WebhookReviewService {
    platform_review: Box<dyn PlatformReviewPort>,
    state: Box<dyn WebhookStatePort>,
}

impl WebhookReviewService {
    pub fn new(
        platform_review: Box<dyn PlatformReviewPort>,
        state: Box<dyn WebhookStatePort>,
    ) -> Self {
        Self {
            platform_review,
            state,
        }
    }

    fn is_review_action(action: &str) -> bool {
        matches!(action, "opened" | "reopened" | "synchronize")
    }

    fn workflow(message: impl Into<String>) -> ReviewApplicationError {
        ReviewApplicationError::Workflow(message.into())
    }

    fn state_error(error: WebhookStateError) -> ReviewApplicationError {
        Self::workflow(error.message().to_owned())
    }

    fn fail_delivery(&self, delivery_id: &NonEmptyText, message: String) -> ReviewApplicationError {
        let error = NonEmptyText::new(message.clone())
            .unwrap_or_else(|_| NonEmptyText::new("webhook review failed").expect("valid text"));
        let _ = self.state.fail_delivery(delivery_id, &error);
        Self::workflow(message)
    }

    fn parse_request(
        request: &WebhookReviewRequest,
    ) -> Result<(NonEmptyText, NonEmptyText, RepositoryPath), ReviewApplicationError> {
        let delivery_id = NonEmptyText::new(request.delivery_id().to_owned())
            .map_err(|error| Self::workflow(format!("{error:?}")))?;
        let action = NonEmptyText::new(request.action().to_owned())
            .map_err(|error| Self::workflow(format!("{error:?}")))?;
        let repository = RepositoryPath::new(request.repository().to_owned())
            .map_err(|error| Self::workflow(format!("{error:?}")))?;
        Ok((delivery_id, action, repository))
    }
}

impl WebhookReviewPort for WebhookReviewService {
    fn execute(
        &self,
        request: WebhookReviewRequest,
    ) -> Result<WebhookReviewResponse, ReviewApplicationError> {
        let (delivery_id, action, repository) = Self::parse_request(&request)?;
        if !Self::is_review_action(action.as_str()) {
            return Ok(WebhookReviewResponse::new(WebhookReviewStatus::Ignored));
        }
        let status = self
            .state
            .is_configured(&repository)
            .map_err(Self::state_error)?;
        if status == WebhookRepositoryStatus::Unconfigured {
            return Ok(WebhookReviewResponse::new(WebhookReviewStatus::Ignored));
        }
        let claim = self
            .state
            .begin_delivery(&delivery_id, &repository, &action)
            .map_err(Self::state_error)?;
        if claim == WebhookDeliveryClaim::AlreadyCompleted {
            return Ok(WebhookReviewResponse::new(WebhookReviewStatus::Ignored));
        }
        let review = self
            .platform_review
            .execute(PlatformReviewRequest::new(
                repository.as_str().to_owned(),
                request.pull_request_number(),
            ))
            .map_err(|error| self.fail_delivery(&delivery_id, format!("{error:?}")))?;
        self.state
            .complete_delivery(&delivery_id)
            .map_err(|error| self.fail_delivery(&delivery_id, error.message().to_owned()))?;
        let _ = review;
        Ok(WebhookReviewResponse::new(WebhookReviewStatus::Reviewed))
    }
}
