trait ValidInboundPort {
    // ok: rust-related-inbound-port-request-response-contract
    fn execute(
        &self,
        request: ReviewRequest,
    ) -> Result<ReviewResponse, ReviewError>;
}
