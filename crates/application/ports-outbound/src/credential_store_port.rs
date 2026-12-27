use std::error::Error;
use std::fmt;

use value_objects::{CredentialStoreResult, NonEmptyText, RepositoryPath};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CredentialStoreError {
    /// The credential or encryption key is invalid.
    Invalid(String),
    /// The backing credential store is unavailable.
    Unavailable(String),
    /// The requested operation conflicts with an existing store constraint.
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
impl fmt::Display for CredentialStoreError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.message())
    }
}

impl Error for CredentialStoreError {}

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
