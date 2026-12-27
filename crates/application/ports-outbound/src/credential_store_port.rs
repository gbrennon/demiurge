use value_objects::{CredentialStoreResult, NonEmptyText, RepositoryPath};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CredentialStoreError {
    /// The credential or encryption key is invalid.
    #[error("{0}")]
    Invalid(String),
    /// The backing credential store is unavailable.
    #[error("{0}")]
    Unavailable(String),
    /// The requested operation conflicts with an existing store constraint.
    #[error("{0}")]
    Conflict(String),
}

impl CredentialStoreError {
    pub fn message(&self) -> &str {
        match self {
            Self::Invalid(message) | Self::Unavailable(message) | Self::Conflict(message) => {
                message
            }
        }
    }
}

pub trait CredentialStorePort: Send + Sync {
    fn store_credential(
        &self,
        provider: &NonEmptyText,
        repository: Option<&RepositoryPath>,
        credential: &NonEmptyText,
    ) -> Result<CredentialStoreResult, CredentialStoreError>;

    /// Returns the repository credential when present, otherwise the provider-global credential.
    fn get_credential(
        &self,
        provider: &NonEmptyText,
        repository: Option<&RepositoryPath>,
    ) -> Result<Option<NonEmptyText>, CredentialStoreError>;
}
