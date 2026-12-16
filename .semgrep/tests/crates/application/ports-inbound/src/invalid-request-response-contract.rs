trait InvalidInboundPort {
    // ruleid: rust-related-inbound-port-request-response-contract
    fn execute(
        &self,
        request: ReviewRequest,
        extra: String,
    ) -> Result<ReviewResponse, ReviewError>;
}

trait InvalidRequestName {
    // ruleid: rust-related-inbound-port-request-response-contract
    fn execute(
        &self,
        request: String,
    ) -> Result<ReviewResponse, ReviewError>;
}

trait InvalidResponseName {
    // ruleid: rust-related-inbound-port-request-response-contract
    fn execute(
        &self,
        request: ReviewRequest,
    ) -> Result<String, ReviewError>;
}
