use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use git_host::{ForgejoGitHost, GitHostCredentialProvider};
use llm::OpenAiCompatibleLlm;
use ports_outbound::{PullRequestError, PullRequestPort, RepositoryPort, ReviewModelPort};
use services::ReviewService;
use vcs::{GitCommandExecutor, GitVcs};

use crate::credentials::EncryptedCredentialStore;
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
        self.0.token_for(repository)
    }
}
