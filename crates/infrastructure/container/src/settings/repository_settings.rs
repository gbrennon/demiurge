use serde::Deserialize;

#[derive(Deserialize)]
pub struct RepositorySettings {
    name: String,
}

impl RepositorySettings {
    pub fn name(&self) -> &str {
        &self.name
    }
}
