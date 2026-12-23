use value_objects::CredentialStoreResult;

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

pub trait CredentialStorePort {
    fn store(
        &self,
        provider: &str,
        repository: Option<&str>,
        credential: &str,
    ) -> Result<CredentialStoreResult, CredentialStoreError>;
}
