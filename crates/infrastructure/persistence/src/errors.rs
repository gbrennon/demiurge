#[derive(Debug, thiserror::Error)]
pub enum CredentialError {
    #[error("credential key is missing or invalid")]
    InvalidKey,
    #[error("credential ciphertext could not be decrypted")]
    DecryptionFailed,
    #[error("credential plaintext is not valid UTF-8")]
    InvalidUtf8,
    #[error("credential database connection failed")]
    Connection(#[source] diesel::ConnectionError),
    #[error("credential database operation failed")]
    Database(#[source] diesel::result::Error),
    #[error("credential database migration failed")]
    Migration(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("credential database path is not valid UTF-8")]
    InvalidDatabasePath,
    #[error("credential database connection lock is poisoned")]
    ConnectionPoisoned,
}

#[derive(Debug, thiserror::Error)]
pub enum WebhookStateError {
    #[error("webhook state database connection failed")]
    Connection(#[source] diesel::ConnectionError),
    #[error("webhook state database operation failed")]
    Database(#[source] diesel::result::Error),
    #[error("webhook state database migration failed")]
    Migration(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("webhook state database path is not valid UTF-8")]
    InvalidDatabasePath,
    #[error("webhook state database connection lock is poisoned")]
    ConnectionPoisoned,
    #[error("webhook repository state operation failed: {0}")]
    RepositoryState(String),
}
