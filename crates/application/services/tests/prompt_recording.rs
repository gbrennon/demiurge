mod tests {
    use std::sync::{Arc, Mutex};

    use ports_inbound::{ReviewPort, ReviewRequest};
    use ports_outbound::{ReviewModelError, ReviewModelPort};
    use services::ReviewService;
    use value_objects::{ReviewModelRequest, ReviewModelResponse};

    struct RecordingReviewModel {
        requests: Arc<Mutex<Vec<ReviewModelRequest>>>,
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
            Ok(ReviewModelResponse::text("Review completed.".to_owned()))
        }
    }

    #[test]
    fn sends_pull_request_context_to_the_review_model() {
        let requests = Arc::new(Mutex::new(Vec::new()));
        let service = ReviewService::new(Box::new(RecordingReviewModel {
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
            .expect("recording review model should succeed");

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
