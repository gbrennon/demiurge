use value_objects::{
    NonEmptyText, RepositoryPath, WebhookDeliveryClaim, WebhookRepositoryStatus,
    WebhookStateMutation,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebhookStateError {
    Message(String),
}

impl WebhookStateError {
    pub fn new(message: impl Into<String>) -> Self {
        Self::Message(message.into())
    }

    pub fn message(&self) -> &str {
        match self {
            Self::Message(message) => message,
        }
    }
}

pub trait WebhookStatePort {
    fn synchronize_repositories(
        &self,
        repositories: Vec<RepositoryPath>,
    ) -> Result<WebhookStateMutation, WebhookStateError>;

    fn is_configured(
        &self,
        repository: &RepositoryPath,
    ) -> Result<WebhookRepositoryStatus, WebhookStateError>;

    fn begin_delivery(
        &self,
        delivery_id: &NonEmptyText,
        repository: &RepositoryPath,
        action: &NonEmptyText,
    ) -> Result<WebhookDeliveryClaim, WebhookStateError>;

    fn complete_delivery(
        &self,
        delivery_id: &NonEmptyText,
    ) -> Result<WebhookStateMutation, WebhookStateError>;

    fn fail_delivery(
        &self,
        delivery_id: &NonEmptyText,
        error: &NonEmptyText,
    ) -> Result<WebhookStateMutation, WebhookStateError>;
}
