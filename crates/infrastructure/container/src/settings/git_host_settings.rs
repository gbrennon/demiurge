use serde::Deserialize;

#[derive(Deserialize)]
pub struct GitHostSettings {
    endpoint: String,
}

impl GitHostSettings {
    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }
}
