#[derive(Debug, clap::Args)]
pub struct PlatformReviewArgs {
    #[arg(long)]
    repository: String,
    #[arg(long = "pull-request")]
    pull_request: u64,
}

impl PlatformReviewArgs {
    pub fn repository(&self) -> &str {
        &self.repository
    }

    pub fn pull_request(&self) -> u64 {
        self.pull_request
    }
}
