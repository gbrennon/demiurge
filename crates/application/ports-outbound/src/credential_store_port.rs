use value_objects::{CredentialStoreResult, NonEmptyText, RepositoryPath};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CredentialStoreError {
    Message(String),
}

impl CredentialStoreError {
    pub fn new(message: impl Into<String>) -> Self {
        Self::Message(message.into())
    }

    pub fn message(&self) -> &str {
        match self {
            Self::Message(message) => message,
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
