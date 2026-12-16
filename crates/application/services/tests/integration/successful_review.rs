mod tests {
    use ports_inbound::{ReviewPort, ReviewRequest};
    use ports_outbound::{LlmError, LlmPort};
    use services::ReviewService;
    use value_objects::{LlmRequest, LlmResponse};

    struct SuccessfulLlm;

    impl LlmPort for SuccessfulLlm {
        fn request_completion(&self, _request: LlmRequest) -> Result<LlmResponse, LlmError> {
            Ok(LlmResponse::text("No blocking findings.".to_owned()))
        }
    }

    #[test]
    fn returns_the_llm_review() {
        let service = ReviewService::new(Box::new(SuccessfulLlm));
        let request = ReviewRequest::new(
            "gbrennon/demiurge".to_owned(),
            17,
            "Add application review service".to_owned(),
            "+++ b/src/review.rs\n+pub fn review() {}".to_owned(),
        );

        let response = service
            .execute(request)
            .expect("successful LLM response should be returned");

        assert_eq!(response.content(), "No blocking findings.");
    }
}
