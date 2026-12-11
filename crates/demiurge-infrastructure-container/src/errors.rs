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
pub enum ContainerError {}
