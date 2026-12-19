use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use git_host::ForgejoGitHost;
use llm::OpenAiCompatibleLlm;
use persistence::EncryptedCredentialStore;
use ports_outbound::{PullRequestPort, RepositoryPort, ReviewModelPort};
use services::{
    DiscoverReviewCandidatesService, ExecuteReviewService, PlanReviewService, ReviewService,
};
use vcs::{GitCommandExecutor, GitVcs};

use crate::errors::ContainerError;
use crate::git_host_credentials::GitHostCredentials;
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
        let credentials_path = Self::credentials_path()?;
        credentials_path
            .parent()
            .map(fs::create_dir_all)
            .transpose()
            .map_err(ContainerError::CredentialDirectory)?;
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
            Box::new(GitHostCredentials::new(Arc::clone(&self.credentials))),
        ))
    }

    pub fn provide_vcs(&self) -> Box<dyn RepositoryPort> {
        Box::new(GitVcs::new(GitCommandExecutor::new()))
    }

    pub fn provide_review_service(&self) -> ReviewService {
        ReviewService::new(self.provide_llm())
    }

    pub fn provide_discover_review_candidates_service(&self) -> DiscoverReviewCandidatesService {
        DiscoverReviewCandidatesService::new(self.provide_llm())
    }

    pub fn provide_plan_review_service(&self) -> PlanReviewService {
        PlanReviewService::new(self.provide_llm())
    }

    pub fn provide_execute_review_service(&self) -> ExecuteReviewService {
        ExecuteReviewService::new(self.provide_llm())
    }

    pub fn provide_credential_store(&self) -> Arc<EncryptedCredentialStore> {
        Arc::clone(&self.credentials)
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
}
