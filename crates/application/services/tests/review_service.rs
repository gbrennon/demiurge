mod tests {
    use std::sync::{Arc, Mutex};

    use ports_inbound::{ReviewApplicationError, ReviewPort, ReviewRequest};
    use ports_outbound::{ReviewModelError, ReviewModelPort};
    use services::ReviewService;
    use value_objects::{ReviewModelRequest, ReviewModelResponse};

    struct RecordingReviewModel {
        requests: Arc<Mutex<Vec<ReviewModelRequest>>>,
        result: Result<ReviewModelResponse, ReviewModelError>,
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
            self.result.clone()
        }
    }

    fn request() -> ReviewRequest {
        ReviewRequest::new(
            "gbrennon/demiurge".to_owned(),
            17,
            "Add application review service".to_owned(),
            "+++ b/src/review.rs\n+pub fn review() {}".to_owned(),
        )
    }

    fn service(
        result: Result<ReviewModelResponse, ReviewModelError>,
        requests: &Arc<Mutex<Vec<ReviewModelRequest>>>,
    ) -> ReviewService {
        ReviewService::new(Box::new(RecordingReviewModel {
            requests: Arc::clone(requests),
            result,
        }))
    }

    #[test]
    fn returns_the_review_model_review() {
        let requests = Arc::new(Mutex::new(Vec::new()));
        let service = service(
            Ok(ReviewModelResponse::text(
                "No blocking findings.".to_owned(),
            )),
            &requests,
        );

        let response = service
            .execute(request())
            .expect("successful review-model response should be returned");

        assert_eq!(response.content(), "No blocking findings.");
    }

    #[test]
    fn rejects_length_terminated_completion() {
        let requests = Arc::new(Mutex::new(Vec::new()));
        let service = service(
            Ok(ReviewModelResponse::new(
                Some("partial review".to_owned()),
                "length".to_owned(),
            )),
            &requests,
        );

        assert_eq!(
            service.execute(request()),
            Err(ReviewApplicationError::InvalidCompletion(
                "Review model completion did not stop normally".to_owned(),
            ))
        );
    }

    #[test]
    fn preserves_review_model_failures() {
        let requests = Arc::new(Mutex::new(Vec::new()));
        let service = service(
            Err(ReviewModelError::Provider(
                "provider unavailable".to_owned(),
            )),
            &requests,
        );

        let error = service
            .execute(request())
            .expect_err("review model failure should be returned");

        assert_eq!(
            error,
            ReviewApplicationError::ReviewModel(ReviewModelError::Provider(
                "provider unavailable".to_owned(),
            ))
        );
    }

    #[test]
    fn sends_pull_request_context_to_the_review_model() {
        let requests = Arc::new(Mutex::new(Vec::new()));
        let service = service(
            Ok(ReviewModelResponse::text("Review completed.".to_owned())),
            &requests,
        );

        service
            .execute(request())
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
