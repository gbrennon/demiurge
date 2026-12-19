use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::errors::ContainerError;

mod schema;

#[derive(Deserialize)]
pub(super) struct Settings {
    llm: schema::LlmSettings,
    git_host: schema::GitHostSettings,
}

impl Settings {
    pub(super) fn load(path: impl AsRef<Path>) -> Result<Self, ContainerError> {
        let contents = fs::read_to_string(path).map_err(ContainerError::Io)?;
        toml::from_str(&contents).map_err(ContainerError::Toml)
    }

    pub(super) fn llm_endpoint(&self) -> &str {
        self.llm.endpoint()
    }

    pub(super) fn llm_model(&self) -> &str {
        self.llm.model()
    }

    pub(super) fn git_host_endpoint(&self) -> &str {
        self.git_host.endpoint()
    }
}
