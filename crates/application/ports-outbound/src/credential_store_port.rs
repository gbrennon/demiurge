use value_objects::{CredentialStoreResult, NonEmptyText, RepositoryPath};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CredentialStoreError {
    Invalid(String),
    Unavailable(String),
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

    fn get_credential(
        &self,
        provider: &NonEmptyText,
        repository: Option<&RepositoryPath>,
    ) -> Result<Option<NonEmptyText>, CredentialStoreError>;
}
