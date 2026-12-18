pub trait ReviewModelPort {
    // ruleid: rust-related-outbound-port-results-use-domain-types
    fn request_completion(&self, request: ReviewModelRequest) -> String;
}

pub trait DomainLlmPort {
    // ok: rust-related-outbound-port-results-use-domain-types
    fn request_completion(&self, request: ReviewModelRequest) -> Result<ReviewModelResponse, ReviewModelError>;
}

pub trait DomainValuePort {
    // ok: rust-related-outbound-port-results-use-domain-types
    fn value(&self, request: ReviewModelRequest) -> Result<PullRequest, ReviewModelError>;
}

pub struct CustomSuccess;

pub trait InvalidResultPort {
    // ruleid: rust-related-outbound-port-results-use-domain-types
    fn fetch(&self, request: ReviewModelRequest) -> Result<CustomSuccess, ReviewModelError>;
}

pub trait PrimitiveResultPort {
    // ruleid: rust-related-outbound-port-results-use-domain-types
    fn fetch_number(&self, request: ReviewModelRequest) -> Result<u64, ReviewModelError>;
}
pub trait MultilineResultPort {
    // ruleid: rust-related-outbound-port-results-use-domain-types
    fn fetch(
        &self,
        request: ReviewModelRequest,
    ) -> Result<CustomSuccess, ReviewModelError>;
}
pub trait GenericBadResultPort {
    // ruleid: rust-related-outbound-port-results-use-domain-types
    fn fetch<T>(&self, request: ReviewModelRequest) -> u64 {
        0
    }

    // ruleid: rust-related-outbound-port-results-use-domain-types
    fn fetch_result<T>(&self, request: ReviewModelRequest) -> Result<CustomSuccess, ReviewModelError> {
        todo!()
    }
}
