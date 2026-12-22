pub use persistence::{CredentialError, WebhookStateError};

#[derive(Debug, thiserror::Error)]
pub enum ContainerError {
    #[error("settings file I/O failed")]
    Io(#[source] std::io::Error),
    #[error("settings TOML parsing failed")]
    Toml(#[source] toml::de::Error),
    #[error("invalid settings: {0}")]
    InvalidSettings(String),
    #[error("DEMIURGE_ENCRYPTION_KEY is missing or empty")]
    MissingEncryptionKey,
    #[error("DEMIURGE_WEBHOOK_SECRET is missing or empty")]
    MissingWebhookSecret,
    #[error("credential database directory setup failed")]
    CredentialDirectory(#[source] std::io::Error),
    #[error("credential storage failed")]
    Credential(#[source] CredentialError),
    #[error("webhook repository state storage failed")]
    RepositoryState(#[source] WebhookStateError),
    #[error("home directory is unavailable")]
    HomeDirectoryUnavailable,
    #[error("message bus registration failed: {0}")]
    MessageBus(String),
}
