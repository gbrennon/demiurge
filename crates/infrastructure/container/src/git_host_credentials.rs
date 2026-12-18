use std::sync::Arc;

use git_host::GitHostCredentialProvider;
use persistence::EncryptedCredentialStore;
use ports_outbound::PullRequestError;

pub struct GitHostCredentials(Arc<EncryptedCredentialStore>);

impl GitHostCredentials {
    pub fn new(store: Arc<EncryptedCredentialStore>) -> Self {
        Self(store)
    }
}

impl GitHostCredentialProvider for GitHostCredentials {
    fn token_for(&self, repository: &str) -> Result<Option<String>, PullRequestError> {
        self.0
            .get("forgejo", Some(repository))
            .map_err(|error| PullRequestError::Provider(error.to_string()))
    }
}
