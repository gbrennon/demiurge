// ruleid: rust-related-outbound-ports-implemented-only-in-infrastructure
use ports_outbound::LlmPort;

struct Service;
impl LlmPort for Service {
    fn request_completion(&self, _request: LlmRequest) -> Result<LlmResponse, LlmError> {
        todo!()
    }
}

// ruleid: rust-related-outbound-ports-implemented-only-in-infrastructure
impl ports_outbound::LlmPort for QualifiedService {
    fn request_completion(&self, _request: LlmRequest) -> Result<LlmResponse, LlmError> {
        todo!()
    }
}

// ruleid: rust-related-outbound-ports-implemented-only-in-infrastructure
use ports_outbound::LlmPort as CompletionPort;
// ruleid: rust-related-outbound-ports-implemented-only-in-infrastructure
impl CompletionPort for AliasedService {
    fn request_completion(&self, _request: LlmRequest) -> Result<LlmResponse, LlmError> {
        todo!()
    }
}
use ports_outbound::{LlmPort as GroupedCompletionPort, GitHostPort};
// ruleid: rust-related-outbound-ports-implemented-only-in-infrastructure
impl GroupedCompletionPort for GroupedAliasedService {
    fn request_completion(&self, _request: LlmRequest) -> Result<LlmResponse, LlmError> {
        todo!()
    }
}
use ports_outbound::ArtifactOutboundPort as AliasedArtifactPort;
// ruleid: rust-related-outbound-ports-implemented-only-in-infrastructure
impl AliasedArtifactPort for AliasedArtifactService {
    fn store_artifact(&self, _artifact: Artifact) -> Result<(), ArtifactError> {
        todo!()
    }
}
use ports_outbound::{GitHostPort as SingleGroupedPort};
// ruleid: rust-related-outbound-ports-implemented-only-in-infrastructure
impl SingleGroupedPort for SingleGroupedService {
    fn fetch_pull_request(&self, _request: PullRequestRequest) -> Result<GitPullRequest, GitHostError> {
        todo!()
    }
}
use ports_outbound::{GitHostPort, LlmPort as MiddleGroupedPort, ArtifactOutboundPort};
// ruleid: rust-related-outbound-ports-implemented-only-in-infrastructure
impl MiddleGroupedPort for MiddleGroupedService {
    fn request_completion(&self, _request: LlmRequest) -> Result<LlmResponse, LlmError> {
        todo!()
    }
}
mod nested {
    use ports_outbound::LlmPort;

    struct NestedService;
    // ruleid: rust-related-outbound-ports-implemented-only-in-infrastructure
    impl LlmPort for NestedService {
        fn request_completion(&self, _request: LlmRequest) -> Result<LlmResponse, LlmError> {
            todo!()
        }
    }
}

