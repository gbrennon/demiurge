#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebhookReviewRequest {
    delivery_id: String,
    action: String,
    repository: String,
    pull_request_number: u64,
}

impl WebhookReviewRequest {
    pub fn new(
        delivery_id: String,
        action: String,
        repository: String,
        pull_request_number: u64,
    ) -> Self {
        Self {
            delivery_id,
            action,
            repository,
            pull_request_number,
        }
    }

    pub fn delivery_id(&self) -> &str {
        &self.delivery_id
    }

    pub fn action(&self) -> &str {
        &self.action
    }

    pub fn repository(&self) -> &str {
        &self.repository
    }

    pub fn pull_request_number(&self) -> u64 {
        self.pull_request_number
    }
}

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
