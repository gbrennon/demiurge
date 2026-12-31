use crate::PullRequestSnapshot;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoverPullRequestsResponse {
    pull_requests: Vec<PullRequestSnapshot>,
}

impl DiscoverPullRequestsResponse {
    pub fn new(pull_requests: Vec<PullRequestSnapshot>) -> Self {
        Self { pull_requests }
    }

    pub fn pull_requests(&self) -> &[PullRequestSnapshot] {
        &self.pull_requests
    }
}

#[cfg(test)]
mod tests {
    use super::DiscoverPullRequestsResponse;

    #[test]
    fn allows_an_empty_discovery_result() {
        let response = DiscoverPullRequestsResponse::new(Vec::new());

        assert!(response.pull_requests().is_empty());
    }
}
