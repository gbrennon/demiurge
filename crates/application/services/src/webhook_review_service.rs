use ports_inbound::{
    ReviewApplicationError, ReviewRequest, ReviewResponse, WebhookReviewPort, WebhookReviewRequest,
    WebhookReviewResponse, WebhookReviewStatus,
};
use ports_outbound::{PullRequestPort, WebhookStatePort};
use value_objects::{
    NonEmptyText, PullRequestId, RepositoryPath, WebhookDeliveryClaim, WebhookRepositoryStatus,
};

pub struct WebhookReviewService {
    review: Box<dyn ReviewExecutor>,
    pull_request: Box<dyn PullRequestPort>,
    state: Box<dyn WebhookStatePort>,
}

type ReviewTarget = (NonEmptyText, NonEmptyText, PullRequestId);

pub trait ReviewExecutor {
    fn execute_review(
        &self,
        request: ReviewRequest,
    ) -> Result<ReviewResponse, ReviewApplicationError>;
}

impl WebhookReviewService {
    pub fn new(
        review: Box<dyn ReviewExecutor>,
        pull_request: Box<dyn PullRequestPort>,
        state: Box<dyn WebhookStatePort>,
    ) -> Self {
        Self {
            review,
            pull_request,
            state,
        }
    }

    fn parse_repository(
        repository: &str,
    ) -> Result<(NonEmptyText, NonEmptyText), ReviewApplicationError> {
        let (owner, name) = repository
            .split_once('/')
            .ok_or_else(|| Self::workflow("repository must use owner/name format"))?;
        let owner = NonEmptyText::new(owner.to_owned())
            .map_err(|error| Self::workflow(format!("{error:?}")))?;
        let name = NonEmptyText::new(name.to_owned())
            .map_err(|error| Self::workflow(format!("{error:?}")))?;
        Ok((owner, name))
    }

    fn parse_number(number: u64) -> Result<PullRequestId, ReviewApplicationError> {
        PullRequestId::new(number.to_string()).map_err(|error| Self::workflow(format!("{error:?}")))
    }

    fn workflow(message: impl Into<String>) -> ReviewApplicationError {
        ReviewApplicationError::Workflow(message.into())
    }

    fn failure_text(message: &str) -> NonEmptyText {
        NonEmptyText::new(message.to_owned())
            .unwrap_or_else(|_| NonEmptyText::new("webhook review failed").expect("valid text"))
    }

    fn fail_delivery(&self, delivery_id: &NonEmptyText, message: String) -> ReviewApplicationError {
        let _ = self
            .state
            .fail_delivery(delivery_id, &Self::failure_text(&message));
        Self::workflow(message)
    }

    fn claim_delivery(
        &self,
        delivery_id: &NonEmptyText,
        action: &NonEmptyText,
        repository: &RepositoryPath,
    ) -> Result<bool, ReviewApplicationError> {
        let status = self
            .state
            .is_configured(repository)
            .map_err(|error| self.fail_delivery(delivery_id, error.message().to_owned()))?;
        if status == WebhookRepositoryStatus::Unconfigured {
            return Ok(false);
        }
        let claim = self
            .state
            .begin_delivery(delivery_id, repository, action)
            .map_err(|error| self.fail_delivery(delivery_id, error.message().to_owned()))?;
        Ok(claim == WebhookDeliveryClaim::Accepted)
    }

    fn fetch_review_request(
        &self,
        request: &WebhookReviewRequest,
        delivery_id: &NonEmptyText,
        target: &ReviewTarget,
    ) -> Result<ReviewRequest, ReviewApplicationError> {
        let (owner, name, number) = target;
        let pull_request = self
            .pull_request
            .fetch_pull_request(owner, name, number)
            .map_err(|error| self.fail_delivery(delivery_id, format!("{error:?}")))?;
        let diff = self
            .pull_request
            .fetch_pull_request_diff(owner, name, number)
            .map_err(|error| self.fail_delivery(delivery_id, format!("{error:?}")))?;
        Ok(ReviewRequest::new(
            request.repository().to_owned(),
            request.pull_request_number(),
            pull_request.title().as_str().to_owned(),
            diff.stdout().to_owned(),
        ))
    }

    fn publish_review(
        &self,
        delivery_id: &NonEmptyText,
        target: &ReviewTarget,
        review: &ReviewResponse,
    ) -> Result<(), ReviewApplicationError> {
        let (owner, name, number) = target;
        let body = NonEmptyText::new(review.content().to_owned())
            .map_err(|error| self.fail_delivery(delivery_id, format!("{error:?}")))?;
        self.pull_request
            .publish_review_comment(owner, name, number, &body)
            .map_err(|error| self.fail_delivery(delivery_id, format!("{error:?}")))?;
        Ok(())
    }

    fn execute_review(
        &self,
        request: &WebhookReviewRequest,
        delivery_id: &NonEmptyText,
    ) -> Result<WebhookReviewResponse, ReviewApplicationError> {
        let repository = RepositoryPath::new(request.repository().to_owned())
            .map_err(|error| self.fail_delivery(delivery_id, format!("{error:?}")))?;
        let (owner, name) = Self::parse_repository(repository.as_str())
            .map_err(|error| self.fail_delivery(delivery_id, format!("{error:?}")))?;
        let number = Self::parse_number(request.pull_request_number())
            .map_err(|error| self.fail_delivery(delivery_id, format!("{error:?}")))?;
        let target = (owner, name, number);
        let review_request = self.fetch_review_request(request, delivery_id, &target)?;
        let review = self
            .review
            .execute_review(review_request)
            .map_err(|error| self.fail_delivery(delivery_id, format!("{error:?}")))?;
        self.publish_review(delivery_id, &target, &review)?;
        self.state
            .complete_delivery(delivery_id)
            .map_err(|error| self.fail_delivery(delivery_id, error.message().to_owned()))?;
        Ok(WebhookReviewResponse::new(WebhookReviewStatus::Reviewed))
    }
}

impl WebhookReviewPort for WebhookReviewService {
    fn execute(
        &self,
        request: WebhookReviewRequest,
    ) -> Result<WebhookReviewResponse, ReviewApplicationError> {
        let delivery_id = NonEmptyText::new(request.delivery_id().to_owned())
            .map_err(|error| Self::workflow(format!("{error:?}")))?;
        let action = NonEmptyText::new(request.action().to_owned())
            .map_err(|error| self.fail_delivery(&delivery_id, format!("{error:?}")))?;
        let repository = RepositoryPath::new(request.repository().to_owned())
            .map_err(|error| self.fail_delivery(&delivery_id, format!("{error:?}")))?;
        if !self.claim_delivery(&delivery_id, &action, &repository)? {
            return Ok(WebhookReviewResponse::new(WebhookReviewStatus::Ignored));
        }
        self.execute_review(&request, &delivery_id)
    }
}
