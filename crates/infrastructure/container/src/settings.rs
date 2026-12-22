use std::fs;
use std::net::SocketAddr;
use std::path::Path;

use serde::Deserialize;

use crate::errors::ContainerError;

mod container;
mod daemon_settings;
mod git_host_settings;
mod llm_settings;
mod repository_settings;

#[derive(Deserialize)]
struct Settings {
    llm: llm_settings::LlmSettings,
    git_host: git_host_settings::GitHostSettings,
    #[serde(default)]
    daemon: daemon_settings::DaemonSettings,
    #[serde(default)]
    repositories: Vec<repository_settings::RepositorySettings>,
}

impl Settings {
    fn load(path: impl AsRef<Path>) -> Result<Self, ContainerError> {
        let contents = fs::read_to_string(path).map_err(ContainerError::Io)?;
        let settings: Self = toml::from_str(&contents).map_err(ContainerError::Toml)?;
        settings.validate()?;
        Ok(settings)
    }

    fn validate(&self) -> Result<(), ContainerError> {
        self.validate_daemon()?;
        for repository in &self.repositories {
            Self::validate_repository(repository.name())?;
        }
        Ok(())
    }

    fn validate_daemon(&self) -> Result<(), ContainerError> {
        if self.daemon.path().is_empty() || !Path::new(self.daemon.path()).is_absolute() {
            return Err(ContainerError::InvalidSettings(
                "daemon path must be non-empty and absolute".to_owned(),
            ));
        }
        self.daemon.bind().parse::<SocketAddr>().map_err(|error| {
            ContainerError::InvalidSettings(format!("invalid daemon bind address: {error}"))
        })?;
        Ok(())
    }

    fn validate_repository(repository: &str) -> Result<(), ContainerError> {
        let mut segments = repository.split('/');
        let owner = segments.next().unwrap_or_default();
        let name = segments.next().unwrap_or_default();
        if owner.trim().is_empty() || name.trim().is_empty() || segments.next().is_some() {
            return Err(ContainerError::InvalidSettings(format!(
                "repository must use owner/name format: {repository}"
            )));
        }
        Ok(())
    }

    fn llm_endpoint(&self) -> &str {
        self.llm.endpoint()
    }

    fn llm_model(&self) -> &str {
        self.llm.model()
    }

    fn git_host_endpoint(&self) -> &str {
        self.git_host.endpoint()
    }

    fn daemon_bind(&self) -> &str {
        self.daemon.bind()
    }

    fn daemon_path(&self) -> &str {
        self.daemon.path()
    }

    #[allow(dead_code)]
    pub fn repository_names(&self) -> Vec<String> {
        self.repositories
            .iter()
            .map(|repository| repository.name().to_owned())
            .collect()
    }
}

pub use container::Container;
