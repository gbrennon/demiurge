#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WebhookStateMutation;

impl Default for WebhookStateMutation {
    fn default() -> Self {
        Self::new()
    }
}

impl WebhookStateMutation {
    pub fn new() -> Self {
        Self
    }
}
