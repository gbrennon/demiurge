use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};

use super::Settings;
use crate::errors::{ContainerError, WebhookStateError};
use crate::git_host_credentials::GitHostCredentials;
use git_host::ForgejoGitHost;
use llm::OpenAiCompatibleLlm;
use message_bus::InMemoryMessageBus;
use persistence::{EncryptedCredentialStore, SqliteWebhookStateStore};
use ports_inbound::{
    ReviewApplicationError, StoreCredentialPort, StoreCredentialRequest, StoreCredentialResponse,
};
use ports_outbound::{PullRequestPort, ReviewModelPort, WebhookStatePort};
use services::{
    GeneratePullRequestReviewHandler, PlatformReviewService, PublishPullRequestReviewHandler,
    PullRequestFetchedHandler, PullRequestReviewGeneratedHandler,
    PullRequestReviewPublishedHandler, ReviewPullRequestHandler, ReviewService,
    WebhookReviewService,
};
use value_objects::RepositoryPath;

const ENCRYPTION_KEY_ENV: &str = "DEMIURGE_ENCRYPTION_KEY";
const WEBHOOK_SECRET_ENV: &str = "DEMIURGE_WEBHOOK_SECRET";
const XDG_CONFIG_HOME_ENV: &str = "XDG_CONFIG_HOME";
const HOME_ENV: &str = "HOME";

struct SharedWebhookStatePort(Arc<SqliteWebhookStateStore>);

impl WebhookStatePort for SharedWebhookStatePort {
    fn synchronize_repositories(
        &self,
        repositories: Vec<RepositoryPath>,
    ) -> Result<value_objects::WebhookStateMutation, ports_outbound::WebhookStateError> {
        self.0.synchronize_repositories(repositories)
    }

    fn is_configured(
        &self,
        repository: &RepositoryPath,
    ) -> Result<value_objects::WebhookRepositoryStatus, ports_outbound::WebhookStateError> {
        self.0.is_configured(repository)
    }

    fn begin_delivery(
        &self,
        delivery_id: &value_objects::NonEmptyText,
        repository: &RepositoryPath,
        action: &value_objects::NonEmptyText,
    ) -> Result<value_objects::WebhookDeliveryClaim, ports_outbound::WebhookStateError> {
        self.0.begin_delivery(delivery_id, repository, action)
    }

    fn complete_delivery(
        &self,
        delivery_id: &value_objects::NonEmptyText,
    ) -> Result<value_objects::WebhookStateMutation, ports_outbound::WebhookStateError> {
        self.0.complete_delivery(delivery_id)
    }

    fn fail_delivery(
        &self,
        delivery_id: &value_objects::NonEmptyText,
        error: &value_objects::NonEmptyText,
    ) -> Result<value_objects::WebhookStateMutation, ports_outbound::WebhookStateError> {
        self.0.fail_delivery(delivery_id, error)
    }
}

pub struct Container {
    settings: Settings,
    credentials: Arc<EncryptedCredentialStore>,
    webhook_state: Arc<SqliteWebhookStateStore>,
}

struct CredentialStoreProvider {
    credentials: Arc<EncryptedCredentialStore>,
}

impl StoreCredentialPort for CredentialStoreProvider {
    fn execute(
        &self,
        request: StoreCredentialRequest,
    ) -> Result<StoreCredentialResponse, ReviewApplicationError> {
        self.credentials
            .store(
                request.provider(),
                request.repository(),
                request.credential(),
            )
            .map(|()| StoreCredentialResponse::new(true))
            .map_err(|error| ReviewApplicationError::Workflow(error.to_string()))
    }
}

impl Container {
    pub fn from_settings_path(path: impl AsRef<Path>) -> Result<Self, ContainerError> {
        let settings = Settings::load(path)?;
        let database_path = Self::credentials_path()?;
        let credentials = Self::open_credentials(&database_path)?;
        let webhook_state = SqliteWebhookStateStore::open(&database_path)
            .map(Arc::new)
            .map_err(ContainerError::RepositoryState)?;
        let repositories = settings
            .repository_names()
            .into_iter()
            .map(|repository| {
                RepositoryPath::new(repository.clone()).map_err(|_| {
                    ContainerError::InvalidSettings(format!(
                        "repository must not be empty: {repository}"
                    ))
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        webhook_state
            .synchronize_repositories(repositories)
            .map_err(|error| {
                ContainerError::RepositoryState(WebhookStateError::RepositoryState(
                    error.message().to_owned(),
                ))
            })?;
        Ok(Self {
            settings,
            credentials,
            webhook_state,
        })
    }

    fn open_credentials(path: &Path) -> Result<Arc<EncryptedCredentialStore>, ContainerError> {
        let encryption_key = Self::encryption_key()?;
        path.parent()
            .map(fs::create_dir_all)
            .transpose()
            .map_err(ContainerError::CredentialDirectory)?;
        EncryptedCredentialStore::open(path, &encryption_key)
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

    pub fn provide_review_service(&self) -> ReviewService {
        ReviewService::new(self.provide_llm())
    }
    pub fn provide_store_credential_port(&self) -> Box<dyn StoreCredentialPort> {
        Box::new(CredentialStoreProvider {
            credentials: Arc::clone(&self.credentials),
        })
    }

    pub fn provide_platform_review_service(&self) -> Result<PlatformReviewService, ContainerError> {
        let bus = InMemoryMessageBus::new();
        let (sender, results) = mpsc::channel();
        Self::register_fetch_stage(&bus, self.provide_git_host())?;
        Self::register_generation_stage(&bus, self.provide_llm())?;
        Self::register_publish_stage(&bus, self.provide_git_host(), sender)?;
        Ok(PlatformReviewService::new(Box::new(bus), results))
    }

    pub fn provide_webhook_review_service(&self) -> Result<WebhookReviewService, ContainerError> {
        let platform = self.provide_platform_review_service()?;
        Ok(WebhookReviewService::new(
            Box::new(platform),
            Box::new(SharedWebhookStatePort(Arc::clone(&self.webhook_state))),
        ))
    }

    pub fn webhook_runtime_settings(&self) -> Result<(String, String, String), ContainerError> {
        let secret = env::var(WEBHOOK_SECRET_ENV)
            .ok()
            .filter(|secret| !secret.is_empty())
            .ok_or(ContainerError::MissingWebhookSecret)?;
        Ok((
            self.settings.daemon_bind().to_owned(),
            self.settings.daemon_path().to_owned(),
            secret,
        ))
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
