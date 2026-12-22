pub struct GeneratePullRequestReview {
    repository: String,
    pull_request_number: u64,
    title: String,
    diff: String,
}

impl GeneratePullRequestReview {
    pub fn new(repository: String, pull_request_number: u64, title: String, diff: String) -> Self {
        Self {
            repository,
            pull_request_number,
            title,
            diff,
        }
    }

    pub fn repository(&self) -> &str {
        &self.repository
    }

    pub fn pull_request_number(&self) -> u64 {
        self.pull_request_number
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn diff(&self) -> &str {
        &self.diff
    }
}
