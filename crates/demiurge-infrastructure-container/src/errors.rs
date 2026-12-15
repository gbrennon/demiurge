#[derive(Debug, thiserror::Error)]
pub enum CredentialError {
    #[error("credential key is missing or invalid")]
    InvalidKey,
    #[error("credential ciphertext could not be decrypted")]
    DecryptionFailed,
    #[error("credential plaintext is not valid UTF-8")]
    InvalidUtf8,
    #[error("credential storage database operation failed")]
    Database(#[source] rusqlite::Error),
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
