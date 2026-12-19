use serde::Deserialize;

#[derive(Deserialize)]
pub struct LlmSettings {
    endpoint: String,
    model: String,
}

impl LlmSettings {
    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }

    pub fn model(&self) -> &str {
        &self.model
    }
}
