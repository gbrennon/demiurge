use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use git_host::{ForgejoGitHost, GitHostCredentialProvider};
use llm::OpenAiCompatibleLlm;
use persistence::EncryptedCredentialStore;
use ports_outbound::{PullRequestError, PullRequestPort, RepositoryPort, ReviewModelPort};
use services::ReviewService;
use vcs::{GitCommandExecutor, GitVcs};

use crate::errors::ContainerError;
use crate::settings::Settings;

const ENCRYPTION_KEY_ENV: &str = "DEMIURGE_ENCRYPTION_KEY";
const XDG_CONFIG_HOME_ENV: &str = "XDG_CONFIG_HOME";
const HOME_ENV: &str = "HOME";

pub struct Container {
    settings: Settings,
    credentials: Arc<EncryptedCredentialStore>,
}

impl Container {
    pub fn from_settings_path(path: impl AsRef<Path>) -> Result<Self, ContainerError> {
        let settings = Settings::load(path)?;
        let encryption_key = env::var(ENCRYPTION_KEY_ENV)
            .ok()
            .filter(|key| !key.is_empty())
            .ok_or(ContainerError::MissingEncryptionKey)?;
        let credentials_path = credentials_path()?;
        if let Some(parent) = credentials_path.parent() {
            fs::create_dir_all(parent).map_err(ContainerError::CredentialDirectory)?;
        }
        let credentials = Arc::new(
            EncryptedCredentialStore::open(&credentials_path, &encryption_key)
                .map_err(ContainerError::Credential)?,
        );

        Ok(Self {
            settings,
            credentials,
        })
    }

    pub fn provide_llm(&self) -> Box<dyn ReviewModelPort> {
        Box::new(OpenAiCompatibleLlm::new(
            self.settings.llm_endpoint().to_owned(),
            self.settings.llm_model().to_owned(),
        ))
    }

    pub fn provide_git_host(&self) -> Box<dyn PullRequestPort> {
        Box::new(ForgejoGitHost::new(
            self.settings.git_host_endpoint().to_owned(),
            Box::new(Credentials(Arc::clone(&self.credentials))),
        ))
    }

    pub fn provide_vcs(&self) -> Box<dyn RepositoryPort> {
        Box::new(GitVcs::new(GitCommandExecutor::new()))
    }

    pub fn provide_review_service(&self) -> ReviewService {
        ReviewService::new(self.provide_llm())
    }

    pub fn store_credential(
        &self,
        provider: &str,
        repository: Option<&str>,
        credential: &str,
    ) -> Result<(), ContainerError> {
        self.credentials
            .store(provider, repository, credential)
            .map_err(ContainerError::Credential)
    }
}

fn credentials_path() -> Result<PathBuf, ContainerError> {
    let config_home = env::var_os(XDG_CONFIG_HOME_ENV)
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            env::var_os(HOME_ENV)
                .filter(|path| !path.is_empty())
                .map(|path| PathBuf::from(path).join(".config"))
        })
        .ok_or(ContainerError::HomeDirectoryUnavailable)?;
    Ok(config_home.join("demiurge").join("credentials.sqlite3"))
}

struct Credentials(Arc<EncryptedCredentialStore>);

impl GitHostCredentialProvider for Credentials {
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

    use super::Credentials;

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
        let adapter = ForgejoGitHost::new(endpoint, Box::new(Credentials(Arc::new(store))));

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
