pub struct PullRequestReviewPublished {
    repository: String,
    pull_request_number: u64,
    body: String,
}

impl PullRequestReviewPublished {
    pub fn new(repository: String, pull_request_number: u64, body: String) -> Self {
        Self {
            repository,
            pull_request_number,
            body,
        }
    }

    pub fn repository(&self) -> &str {
        &self.repository
    }

    pub fn pull_request_number(&self) -> u64 {
        self.pull_request_number
    }

    pub fn body(&self) -> &str {
        &self.body
    }
}
