mod tests {
    use std::sync::{Arc, Mutex};

    use ports_inbound::{ExecuteReviewPort, ExecuteReviewRequest};
    use ports_outbound::{ReviewModelError, ReviewModelPort};
    use services::ExecuteReviewService;
    use value_objects::{ReviewModelRequest, ReviewModelResponse};

    struct RecordingReviewModel {
        requests: Arc<Mutex<Vec<ReviewModelRequest>>>,
        response: ReviewModelResponse,
    }

    impl ReviewModelPort for RecordingReviewModel {
        fn request_completion(
            &self,
            request: ReviewModelRequest,
        ) -> Result<ReviewModelResponse, ReviewModelError> {
            self.requests
                .lock()
                .expect("request storage should not be poisoned")
                .push(request);
            Ok(self.response.clone())
        }
    }

    #[test]
    fn executes_review_with_candidate_and_plan_context() {
        let requests = Arc::new(Mutex::new(Vec::new()));
        let service = ExecuteReviewService::new(Box::new(RecordingReviewModel {
            requests: Arc::clone(&requests),
            response: ReviewModelResponse::text("{\"verdict\":\"commented\"}".to_owned()),
        }));
        let request = ExecuteReviewRequest::new(
            "{\"candidate\":1}".to_owned(),
            "{\"steps\":[\"inspect\"]}".to_owned(),
        );

        let response = service.execute(request).expect("review execution succeeds");

        assert_eq!(response.review_json(), "{\"verdict\":\"commented\"}");
        let prompt = requests
            .lock()
            .expect("request storage should not be poisoned")[0]
            .prompt()
            .to_owned();
        assert!(prompt.contains("{\"candidate\":1}"));
        assert!(prompt.contains("{\"steps\":[\"inspect\"]}"));
    }
}
