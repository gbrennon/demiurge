use std::sync::Arc;

use git_host::GitHostCredentialProvider;
use persistence::EncryptedCredentialStore;
use ports_outbound::PullRequestError;

pub(crate) struct GitHostCredentials(Arc<EncryptedCredentialStore>);

impl GitHostCredentials {
    pub(crate) fn new(store: Arc<EncryptedCredentialStore>) -> Self {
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

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::thread;

    use git_host::ForgejoGitHost;
    use persistence::EncryptedCredentialStore;
    use ports_outbound::PullRequestPort;
    use tempfile::TempDir;
    use tiny_http::{Response, Server};

    use super::GitHostCredentials;

    const KEY: &str = "store encryption key";
    const TOKEN: &str = "credential-token";

    #[test]
    fn sends_stored_credential_as_forgejo_authorization_header() {
        let directory = TempDir::new().expect("temporary directory");
        let database_path = directory.path().join("credentials.sqlite");
        let store =
            EncryptedCredentialStore::open(database_path, KEY).expect("credential store opens");
        store
            .store("forgejo", None, TOKEN)
            .expect("credential stores");

        let server = Server::http("127.0.0.1:0").expect("bind test server");
        let endpoint = format!("http://{}", server.server_addr());
        let server_thread = thread::spawn(move || {
            let request = server.recv().expect("accept test request");
            let authorization = request
                .headers()
                .iter()
                .find(|header| header.field.equiv("Authorization"))
                .map(|header| header.value.as_str().to_owned());
            request
                .respond(Response::from_string(
                    r#"{"number":7,"title":"Improve review","head":{"sha":"abc123","ref":"feature/reviews"},"base":{"ref":"main"}}"#,
                ))
                .expect("write test response");
            authorization
        });
        let adapter = ForgejoGitHost::new(endpoint, Box::new(GitHostCredentials(Arc::new(store))));

        adapter
            .fetch_pull_request(
                &value_objects::NonEmptyText::new("acme").expect("valid owner"),
                &value_objects::NonEmptyText::new("demo").expect("valid repository"),
                &value_objects::PullRequestId::new("7").expect("valid pull request"),
            )
            .expect("pull request should parse");

        assert_eq!(
            server_thread
                .join()
                .expect("test server should finish")
                .as_deref(),
            Some("token credential-token")
        );
    }
}
