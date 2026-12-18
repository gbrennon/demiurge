use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::errors::ContainerError;

mod schema;

#[derive(Deserialize)]
pub(crate) struct Settings {
    llm: schema::LlmSettings,
    git_host: schema::GitHostSettings,
}

impl Settings {
    pub(crate) fn load(path: impl AsRef<Path>) -> Result<Self, ContainerError> {
        let contents = fs::read_to_string(path).map_err(ContainerError::Io)?;
        toml::from_str(&contents).map_err(ContainerError::Toml)
    }

    pub(crate) fn llm_endpoint(&self) -> &str {
        self.llm.endpoint()
    }

    pub(crate) fn llm_model(&self) -> &str {
        self.llm.model()
    }

    pub(crate) fn git_host_endpoint(&self) -> &str {
        self.git_host.endpoint()
    }
}
