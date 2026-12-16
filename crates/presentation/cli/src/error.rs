#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct CliError(String);

impl CliError {
    pub fn arguments(error: clap::Error) -> Self {
        Self(error.to_string())
    }

    pub fn application(error: String) -> Self {
        Self(error)
    }
}
