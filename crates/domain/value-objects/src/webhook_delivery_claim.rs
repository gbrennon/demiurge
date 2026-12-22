#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebhookDeliveryClaim {
    Accepted,
    AlreadyCompleted,
}
