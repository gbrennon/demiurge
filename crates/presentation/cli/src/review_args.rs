#[derive(Debug, clap::Args)]
pub struct ReviewArgs {
    #[arg(long)]
    repository: String,
    #[arg(long = "pull-request")]
    pull_request: u64,
    #[arg(long)]
    title: String,
    #[arg(long)]
    diff: String,
}

impl ReviewArgs {
    pub fn repository(&self) -> &str {
        &self.repository
    }

    pub fn pull_request(&self) -> u64 {
        self.pull_request
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn diff(&self) -> &str {
        &self.diff
    }
}
