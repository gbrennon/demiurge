#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebhookDeliveryClaim {
    Accepted,
    AlreadyCompleted,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebhookStateError {
    Message(String),
}

impl WebhookStateError {
    pub fn new(message: String) -> Self {
        Self::Message(message)
    }

    pub fn message(&self) -> &str {
        match self {
            Self::Message(message) => message,
        }
    }
}

pub trait WebhookStatePort {
    fn synchronize_repositories(&self, repositories: &[String]) -> Result<(), WebhookStateError>;

    fn is_configured(&self, repository: &str) -> Result<bool, WebhookStateError>;

    fn begin_delivery(
        &self,
        delivery_id: &str,
        repository: &str,
        action: &str,
    ) -> Result<WebhookDeliveryClaim, WebhookStateError>;

    fn complete_delivery(&self, delivery_id: &str) -> Result<(), WebhookStateError>;

    fn fail_delivery(&self, delivery_id: &str, error: &str) -> Result<(), WebhookStateError>;
}
