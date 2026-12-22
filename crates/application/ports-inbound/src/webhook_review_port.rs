use crate::{ReviewApplicationError, WebhookReviewRequest, WebhookReviewResponse};

pub trait WebhookReviewPort {
    fn execute(
        &self,
        request: WebhookReviewRequest,
    ) -> Result<WebhookReviewResponse, ReviewApplicationError>;
}
