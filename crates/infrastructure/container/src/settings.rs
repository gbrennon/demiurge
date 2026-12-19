use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::errors::ContainerError;

#[derive(Deserialize)]
struct Settings {
    llm: LlmSettings,
    git_host: GitHostSettings,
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

#[derive(Deserialize)]
struct LlmSettings {
    endpoint: String,
    model: String,
}

impl LlmSettings {
    fn endpoint(&self) -> &str {
        &self.endpoint
    }

    fn model(&self) -> &str {
        &self.model
    }
}

#[derive(Deserialize)]
struct GitHostSettings {
    endpoint: String,
}

impl GitHostSettings {
    fn endpoint(&self) -> &str {
        &self.endpoint
    }
}

mod container;

pub use container::Container;
