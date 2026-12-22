use serde::Deserialize;

#[derive(Deserialize)]
pub struct DaemonSettings {
    bind: String,
    path: String,
}

impl DaemonSettings {
    pub fn bind(&self) -> &str {
        &self.bind
    }

    pub fn path(&self) -> &str {
        &self.path
    }
}

impl Default for DaemonSettings {
    fn default() -> Self {
        Self {
            bind: "127.0.0.1:8080".to_owned(),
            path: "/webhooks/forgejo".to_owned(),
        }
    }
}
