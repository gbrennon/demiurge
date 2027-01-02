pub trait GitHostPort {
    // ruleid: rust-related-outbound-port-parameters-use-domain-types
    fn fetch_pull_request(&self, owner: String, number: u64) -> Result<GitPullRequest, GitHostError>;
}

// ok: rust-related-outbound-port-parameters-use-domain-types
pub trait DomainGitHostPort {
    fn fetch_pull_request(&self, owner: &NonEmptyText, number: &PullRequestId) -> Result<GitPullRequest, GitHostError>;
}

struct CustomType;

pub trait WrappedBadPort {
    // ruleid: rust-related-outbound-port-parameters-use-domain-types
    fn optional(&self, value: Option<String>) -> Result<GitPullRequest, GitHostError>;

    // ruleid: rust-related-outbound-port-parameters-use-domain-types
    fn vector(&self, value: Vec<u64>) -> Result<GitPullRequest, GitHostError>;

    // ruleid: rust-related-outbound-port-parameters-use-domain-types
    fn reference(&self, value: &String) -> Result<GitPullRequest, GitHostError>;

    // ruleid: rust-related-outbound-port-parameters-use-domain-types
    fn custom(&self, value: CustomType) -> Result<GitPullRequest, GitHostError>;
}
pub trait MultilineBadPort {
    // ruleid: rust-related-outbound-port-parameters-use-domain-types
    fn fetch(
        &self,
        owner: String,
    ) -> Result<GitPullRequest, GitHostError>;
}
pub trait CompositeBadPort {
    // ruleid: rust-related-outbound-port-parameters-use-domain-types
    fn tuple(&self, value: (String, u64)) -> Result<GitPullRequest, GitHostError>;

    // ruleid: rust-related-outbound-port-parameters-use-domain-types
    fn slice(&self, value: &[u8]) -> Result<GitPullRequest, GitHostError>;

    // ruleid: rust-related-outbound-port-parameters-use-domain-types
    fn nested(&self, value: Vec<Option<String>>) -> Result<GitPullRequest, GitHostError>;
}
pub trait GenericBadParameterPort {
    // ruleid: rust-related-outbound-port-parameters-use-domain-types
    fn generic<T>(&self, value: String) -> Result<GitPullRequest, GitHostError>;
}
