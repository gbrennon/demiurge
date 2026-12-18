mod tests {
    use std::sync::{Arc, Mutex};

    use ports_inbound::{ReviewPort, ReviewRequest};
    use ports_outbound::{LlmError, LlmPort};
    use services::ReviewService;
    use value_objects::{LlmRequest, LlmResponse};

    struct RecordingLlm {
        requests: Arc<Mutex<Vec<LlmRequest>>>,
    }

    impl LlmPort for RecordingLlm {
        fn request_completion(&self, request: LlmRequest) -> Result<LlmResponse, LlmError> {
            self.requests
                .lock()
                .expect("request storage should not be poisoned")
                .push(request);
            Ok(LlmResponse::text("Review completed.".to_owned()))
        }
    }

    #[test]
    fn sends_pull_request_context_to_the_llm() {
        let requests = Arc::new(Mutex::new(Vec::new()));
        let service = ReviewService::new(Box::new(RecordingLlm {
            requests: Arc::clone(&requests),
        }));
        let request = ReviewRequest::new(
            "gbrennon/demiurge".to_owned(),
            17,
            "Add application review service".to_owned(),
            "+++ b/src/review.rs\n+pub fn review() {}".to_owned(),
        );

        service
            .execute(request)
            .expect("recording LLM should succeed");

        let recorded = requests
            .lock()
            .expect("request storage should not be poisoned");
        assert_eq!(recorded.len(), 1);
        assert!(recorded[0].prompt().contains("gbrennon/demiurge"));
        assert!(recorded[0].prompt().contains("#17"));
        assert!(
            recorded[0]
                .prompt()
                .contains("Add application review service")
        );
        assert!(recorded[0].prompt().contains("src/review.rs"));
    }
}
