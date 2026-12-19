use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::errors::ContainerError;

mod container;
mod git_host_settings;
mod llm_settings;

#[derive(Deserialize)]
struct Settings {
    llm: llm_settings::LlmSettings,
    git_host: git_host_settings::GitHostSettings,
}

impl Settings {
    fn load(path: impl AsRef<Path>) -> Result<Self, ContainerError> {
        let contents = fs::read_to_string(path).map_err(ContainerError::Io)?;
        toml::from_str(&contents).map_err(ContainerError::Toml)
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
}

pub use container::Container;
