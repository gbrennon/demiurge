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
pub enum ContainerError {
    #[error("settings file I/O failed")]
    Io(#[source] std::io::Error),
    #[error("settings TOML parsing failed")]
    Toml(#[source] toml::de::Error),
    #[error("DEMIURGE_ENCRYPTION_KEY is missing or empty")]
    MissingEncryptionKey,
    #[error("credential database directory setup failed")]
    CredentialDirectory(#[source] std::io::Error),
    #[error("credential storage failed")]
    Credential(#[source] CredentialError),
    #[error("home directory is unavailable")]
    HomeDirectoryUnavailable,
}
