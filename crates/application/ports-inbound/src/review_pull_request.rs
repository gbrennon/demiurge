pub struct ReviewPullRequest {
    repository: String,
    pull_request_number: u64,
}

impl ReviewPullRequest {
    pub fn new(repository: String, pull_request_number: u64) -> Self {
        Self {
            repository,
            pull_request_number,
        }
    }

    pub fn repository(&self) -> &str {
        &self.repository
    }

    pub fn pull_request_number(&self) -> u64 {
        self.pull_request_number
    }
}
