#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebhookRuntimeSettings {
    bind: String,
    path: String,
    secret: String,
}

impl WebhookRuntimeSettings {
    pub fn new(bind: String, path: String, secret: String) -> Self {
        Self { bind, path, secret }
    }

    pub fn bind(&self) -> &str {
        &self.bind
    }

    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn secret(&self) -> &str {
        &self.secret
    }
}
