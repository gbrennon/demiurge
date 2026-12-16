use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct LlmSettings {
    endpoint: String,
    model: String,
}

impl LlmSettings {
    pub(crate) fn endpoint(&self) -> &str {
        &self.endpoint
    }

    pub(crate) fn model(&self) -> &str {
        &self.model
    }
}

#[derive(Deserialize)]
pub(crate) struct GitHostSettings {
    endpoint: String,
}

impl GitHostSettings {
    pub(crate) fn endpoint(&self) -> &str {
        &self.endpoint
    }
}
