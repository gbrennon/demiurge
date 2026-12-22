use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};

use git_host::ForgejoGitHost;
use llm::OpenAiCompatibleLlm;
use message_bus::InMemoryMessageBus;
use persistence::EncryptedCredentialStore;
use ports_outbound::{PullRequestPort, RepositoryPort, ReviewModelPort};
use services::{
    ExecuteReviewService, GeneratePullRequestReviewHandler, PlanReviewService,
    PlatformReviewService, PublishPullRequestReviewHandler, PullRequestFetchedHandler,
    PullRequestReviewGeneratedHandler, PullRequestReviewPublishedHandler, ReviewPullRequestHandler,
    ReviewService,
};
use vcs::{GitCommandExecutor, GitVcs};

use super::Settings;
use crate::errors::ContainerError;
use crate::git_host_credentials::GitHostCredentials;

const ENCRYPTION_KEY_ENV: &str = "DEMIURGE_ENCRYPTION_KEY";
const XDG_CONFIG_HOME_ENV: &str = "XDG_CONFIG_HOME";
const HOME_ENV: &str = "HOME";

pub struct Container {
    settings: Settings,
    credentials: Arc<EncryptedCredentialStore>,
}

impl Container {
    pub fn from_settings_path(path: impl AsRef<Path>) -> Result<Self, ContainerError> {
        Ok(Self {
            settings: Settings::load(path)?,
            credentials: Self::open_credentials()?,
        })
    }

    fn open_credentials() -> Result<Arc<EncryptedCredentialStore>, ContainerError> {
        let encryption_key = Self::encryption_key()?;
        let credentials_path = Self::credentials_path()?;
        credentials_path
            .parent()
            .map(fs::create_dir_all)
            .transpose()
            .map_err(ContainerError::CredentialDirectory)?;
        EncryptedCredentialStore::open(&credentials_path, &encryption_key)
            .map(Arc::new)
            .map_err(ContainerError::Credential)
    }

    fn encryption_key() -> Result<String, ContainerError> {
        env::var(ENCRYPTION_KEY_ENV)
            .ok()
            .filter(|key| !key.is_empty())
            .ok_or(ContainerError::MissingEncryptionKey)
    }

    fn provide_llm(&self) -> Box<dyn ReviewModelPort> {
        Box::new(OpenAiCompatibleLlm::new(
            self.settings.llm_endpoint().to_owned(),
            self.settings.llm_model().to_owned(),
        ))
    }

    fn provide_git_host(&self) -> Box<dyn PullRequestPort> {
        Box::new(ForgejoGitHost::new(
            self.settings.git_host_endpoint().to_owned(),
            Box::new(GitHostCredentials::new(Arc::clone(&self.credentials))),
        ))
    }

    fn provide_vcs(&self) -> Box<dyn RepositoryPort> {
        Box::new(GitVcs::new(GitCommandExecutor::new()))
    }

    pub fn provide_review_service(&self) -> ReviewService {
        ReviewService::new(self.provide_llm())
    }

    pub fn provide_platform_review_service(&self) -> Result<PlatformReviewService, ContainerError> {
        let bus = InMemoryMessageBus::new();
        let (sender, results) = mpsc::channel();
        Self::register_fetch_stage(&bus, self.provide_git_host())?;
        Self::register_generation_stage(&bus, self.provide_llm())?;
        Self::register_publish_stage(&bus, self.provide_git_host(), sender)?;
        Ok(PlatformReviewService::new(Box::new(bus), results))
    }

    fn register_fetch_stage(
        bus: &InMemoryMessageBus,
        host: Box<dyn PullRequestPort>,
    ) -> Result<(), ContainerError> {
        bus.register_command_handler(ReviewPullRequestHandler::new(host, Box::new(bus.clone())))
            .map_err(|error| ContainerError::MessageBus(format!("{error:?}")))?;
        bus.register_event_handler(PullRequestFetchedHandler::new(Box::new(bus.clone())))
            .map_err(|error| ContainerError::MessageBus(format!("{error:?}")))
    }

    fn register_generation_stage(
        bus: &InMemoryMessageBus,
        model: Box<dyn ReviewModelPort>,
    ) -> Result<(), ContainerError> {
        bus.register_command_handler(GeneratePullRequestReviewHandler::new(
            model,
            Box::new(bus.clone()),
        ))
        .map_err(|error| ContainerError::MessageBus(format!("{error:?}")))?;
        bus.register_event_handler(PullRequestReviewGeneratedHandler::new(Box::new(
            bus.clone(),
        )))
        .map_err(|error| ContainerError::MessageBus(format!("{error:?}")))
    }

    fn register_publish_stage(
        bus: &InMemoryMessageBus,
        host: Box<dyn PullRequestPort>,
        results: mpsc::Sender<Result<String, String>>,
    ) -> Result<(), ContainerError> {
        bus.register_command_handler(PublishPullRequestReviewHandler::new(
            host,
            Box::new(bus.clone()),
        ))
        .map_err(|error| ContainerError::MessageBus(format!("{error:?}")))?;
        bus.register_event_handler(PullRequestReviewPublishedHandler::new(results))
            .map_err(|error| ContainerError::MessageBus(format!("{error:?}")))
    }

    fn provide_plan_review_service(&self) -> PlanReviewService {
        PlanReviewService::new(self.provide_llm())
    }

    fn provide_execute_review_service(&self) -> ExecuteReviewService {
        ExecuteReviewService::new(self.provide_llm())
    }

    fn provide_credential_store(&self) -> Arc<EncryptedCredentialStore> {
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
