mod tests {
    use ports_inbound::{ReviewApplicationError, ReviewPort, ReviewRequest};
    use ports_outbound::{LlmError, LlmPort};
    use services::ReviewService;
    use value_objects::{LlmRequest, LlmResponse};

    struct FailingLlm;

    impl LlmPort for FailingLlm {
        fn request_completion(&self, _request: LlmRequest) -> Result<LlmResponse, LlmError> {
            Err(LlmError::Provider("provider unavailable".to_owned()))
        }
    }

    #[test]
    fn preserves_llm_failures() {
        let service = ReviewService::new(Box::new(FailingLlm));
        let request = ReviewRequest::new(
            "gbrennon/demiurge".to_owned(),
            17,
            "Review".to_owned(),
            "diff".to_owned(),
        );

        let error = service
            .execute(request)
            .expect_err("LLM failure should be returned");

        assert_eq!(
            error,
            ReviewApplicationError::Llm(LlmError::Provider("provider unavailable".to_owned()))
        );
    }
}
