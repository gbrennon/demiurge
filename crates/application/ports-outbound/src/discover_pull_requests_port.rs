use value_objects::{DiscoverPullRequestsResponse, Repository};

use crate::VcsError;

pub trait DiscoverPullRequestsPort {
    fn fetch_pull_requests(
        &self,
        repository: &Repository,
    ) -> Result<DiscoverPullRequestsResponse, VcsError>;
}
