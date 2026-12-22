#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CredentialScope {
    Global,
    Repository(String),
}

pub struct StoreCredentialRequest {
    provider: String,
    scope: CredentialScope,
    credential: String,
}

impl StoreCredentialRequest {
    pub fn new(provider: String, scope: CredentialScope, credential: String) -> Self {
        Self {
            provider,
            scope,
            credential,
        }
    }

    pub fn provider(&self) -> &str {
        &self.provider
    }

    pub fn scope(&self) -> &CredentialScope {
        &self.scope
    }

    pub fn credential(&self) -> &str {
        &self.credential
    }
}

pub struct StoreCredentialResponse {
    verified: bool,
}

impl StoreCredentialResponse {
    pub fn verified() -> Self {
        Self { verified: true }
    }

    pub fn is_verified(&self) -> bool {
        self.verified
    }
}

#[cfg(test)]
mod tests {
    use super::{CredentialScope, StoreCredentialRequest, StoreCredentialResponse};

    #[test]
    fn preserves_global_credential_scope() {
        let request = StoreCredentialRequest::new(
            "forgejo".to_owned(),
            CredentialScope::Global,
            "secret".to_owned(),
        );

        assert_eq!(request.provider(), "forgejo");
        assert_eq!(request.scope(), &CredentialScope::Global);
        assert_eq!(request.credential(), "secret");
    }

    #[test]
    fn preserves_repository_credential_scope() {
        let request = StoreCredentialRequest::new(
            "forgejo".to_owned(),
            CredentialScope::Repository("acme/demo".to_owned()),
            "secret".to_owned(),
        );

        assert_eq!(
            request.scope(),
            &CredentialScope::Repository("acme/demo".to_owned())
        );
    }

    #[test]
    fn response_reports_successful_verification() {
        assert!(StoreCredentialResponse::verified().is_verified());
    }
}
