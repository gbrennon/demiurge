#[derive(Debug, clap::Args)]
pub struct StoreCredentialArgs {
    #[arg(long)]
    provider: String,
    #[arg(long)]
    repository: Option<String>,
    #[arg(long)]
    credential: String,
}

impl StoreCredentialArgs {
    pub fn provider(&self) -> &str {
        &self.provider
    }

    pub fn repository(&self) -> Option<&str> {
        self.repository.as_deref()
    }

    pub fn credential(&self) -> &str {
        &self.credential
    }
}
