pub trait LlmPort {
    // ruleid: rust-related-outbound-port-results-use-domain-types
    fn request_completion(&self, request: LlmRequest) -> String;
}

pub trait DomainLlmPort {
    // ok: rust-related-outbound-port-results-use-domain-types
    fn request_completion(&self, request: LlmRequest) -> Result<LlmResponse, LlmError>;
}

pub trait DomainValuePort {
    // ok: rust-related-outbound-port-results-use-domain-types
    fn value(&self, request: LlmRequest) -> Result<NonEmptyText, LlmError>;
}

pub struct CustomSuccess;

pub trait InvalidResultPort {
    // ruleid: rust-related-outbound-port-results-use-domain-types
    fn fetch(&self, request: LlmRequest) -> Result<CustomSuccess, LlmError>;
}

pub trait PrimitiveResultPort {
    // ruleid: rust-related-outbound-port-results-use-domain-types
    fn fetch_number(&self, request: LlmRequest) -> Result<u64, LlmError>;
}
pub trait MultilineResultPort {
    // ruleid: rust-related-outbound-port-results-use-domain-types
    fn fetch(
        &self,
        request: LlmRequest,
    ) -> Result<CustomSuccess, LlmError>;
}
pub trait GenericBadResultPort {
    // ruleid: rust-related-outbound-port-results-use-domain-types
    fn fetch<T>(&self, request: LlmRequest) -> u64 {
        0
    }

    // ruleid: rust-related-outbound-port-results-use-domain-types
    fn fetch_result<T>(&self, request: LlmRequest) -> Result<CustomSuccess, LlmError> {
        todo!()
    }
}
