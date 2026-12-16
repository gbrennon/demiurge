mod tests {
    use ports_inbound::{ReviewApplicationError, ReviewPort, ReviewRequest};
    use ports_outbound::{LlmError, LlmPort};
    use services::ReviewService;
    use value_objects::{LlmRequest, LlmResponse};

    struct TruncatedLlm;

    impl LlmPort for TruncatedLlm {
        fn request_completion(&self, _request: LlmRequest) -> Result<LlmResponse, LlmError> {
            Ok(LlmResponse::new(
                Some("partial review".to_owned()),
                "length".to_owned(),
            ))
        }
    }

    #[test]
    fn rejects_length_terminated_completion() {
        let service = ReviewService::new(Box::new(TruncatedLlm));
        let request = ReviewRequest::new(
            "gbrennon/demiurge".to_owned(),
            17,
            "Review".to_owned(),
            "diff".to_owned(),
        );

        assert_eq!(
            service.execute(request),
            Err(ReviewApplicationError::InvalidCompletion(
                "LLM completion did not stop normally".to_owned(),
            ))
        );
    }
}
