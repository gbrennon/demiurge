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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreCredentialResponse {
    verified: bool,
}

impl StoreCredentialResponse {
    pub fn new(verified: bool) -> Self {
        Self { verified }
    }

    pub fn is_verified(&self) -> bool {
        self.verified
    }
}

#[cfg(test)]
mod tests {
    use super::{StoreCredentialRequest, StoreCredentialResponse};

    #[test]
    fn preserves_global_credential_scope() {
        let request = StoreCredentialRequest::new("forgejo".to_owned(), None, "secret".to_owned());

        assert_eq!(request.provider(), "forgejo");
        assert_eq!(request.repository(), None);
        assert_eq!(request.credential(), "secret");
    }

    #[test]
    fn preserves_repository_credential_scope() {
        let request = StoreCredentialRequest::new(
            "forgejo".to_owned(),
            Some("acme/demo".to_owned()),
            "secret".to_owned(),
        );

        assert_eq!(request.repository(), Some("acme/demo"));
    }

    #[test]
    fn response_reports_verification_state() {
        assert!(StoreCredentialResponse::new(true).is_verified());
        assert!(!StoreCredentialResponse::new(false).is_verified());
    }
}
