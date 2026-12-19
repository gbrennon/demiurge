use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct LlmSettings {
    endpoint: String,
    model: String,
}

impl LlmSettings {
    pub(super) fn endpoint(&self) -> &str {
        &self.endpoint
    }

    pub(super) fn model(&self) -> &str {
        &self.model
    }
}

#[derive(Deserialize)]
pub(super) struct GitHostSettings {
    endpoint: String,
}

impl GitHostSettings {
    pub(super) fn endpoint(&self) -> &str {
        &self.endpoint
    }
}
