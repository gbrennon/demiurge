use std::sync::Arc;

use git_host::GitHostCredentialProvider;
use persistence::EncryptedCredentialStore;
use ports_outbound::PullRequestError;
use value_objects::{NonEmptyText, RepositoryPath};

pub struct GitHostCredentials(Arc<EncryptedCredentialStore>);

impl GitHostCredentials {
    pub fn new(store: Arc<EncryptedCredentialStore>) -> Self {
        Self(store)
    }
}

impl GitHostCredentialProvider for GitHostCredentials {
    fn token_for(&self, repository: &str) -> Result<Option<String>, PullRequestError> {
        let provider = NonEmptyText::new("forgejo")
            .map_err(|_| PullRequestError::Provider("invalid credential provider".to_owned()))?;
        let scope = RepositoryPath::new(repository.to_owned())
            .map_err(|_| PullRequestError::Provider("invalid credential scope".to_owned()))?;
        self.0
            .get_domain(&provider, Some(&scope))
            .map_err(|error| PullRequestError::Provider(error.to_string()))
    }
}
