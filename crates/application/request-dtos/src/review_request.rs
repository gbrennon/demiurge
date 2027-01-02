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

#[cfg(test)]
mod tests {
    use super::ReviewRequest;

    #[test]
    fn preserves_review_request_fields() {
        let request = ReviewRequest::new(
            "gbrennon/demiurge".to_owned(),
            45,
            "Review changes".to_owned(),
            "diff".to_owned(),
        );

        assert_eq!(request.repository(), "gbrennon/demiurge");
        assert_eq!(request.pull_request_number(), 45);
        assert_eq!(request.title(), "Review changes");
        assert_eq!(request.diff(), "diff");
    }

    #[test]
    fn renders_review_request_prompt() {
        let request = ReviewRequest::new(
            "gbrennon/demiurge".to_owned(),
            45,
            "Review changes".to_owned(),
            "diff".to_owned(),
        );

        assert!(request.to_prompt().contains("#45"));
        assert!(request.to_prompt().contains("Review changes"));
        assert!(request.to_prompt().contains("diff"));
    }
}
