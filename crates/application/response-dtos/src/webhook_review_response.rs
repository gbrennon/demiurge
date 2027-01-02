#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebhookReviewStatus {
    Reviewed,
    Ignored,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebhookReviewResponse {
    Status(WebhookReviewStatus),
}

impl WebhookReviewResponse {
    pub fn new(status: WebhookReviewStatus) -> Self {
        Self::Status(status)
    }

    pub fn status(&self) -> WebhookReviewStatus {
        match self {
            Self::Status(status) => *status,
        }
    }
}
