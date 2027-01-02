#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreCredentialRequest {
    provider: String,
    repository: Option<String>,
    credential: String,
}

impl StoreCredentialRequest {
    pub fn new(provider: String, repository: Option<String>, credential: String) -> Self {
        Self {
            provider,
            repository,
            credential,
        }
    }

    pub fn provider(&self) -> &str {
        &self.provider
    }

    pub fn repository(&self) -> Option<&str> {
        self.repository.as_deref()
    }

    pub fn credential(&self) -> &str {
        &self.credential
    }
}
