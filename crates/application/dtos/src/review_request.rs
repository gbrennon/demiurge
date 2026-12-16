#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewRequest {
    repository: String,
    pull_request_number: u64,
    title: String,
    diff: String,
}

impl ReviewRequest {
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
    pub fn to_prompt(&self) -> String {
        format!(
            "Review pull request #{number} in {repository}.\nTitle: {title}\nDiff:\n{diff}",
            number = self.pull_request_number,
            repository = self.repository,
            title = self.title,
            diff = self.diff,
        )
    }
}
