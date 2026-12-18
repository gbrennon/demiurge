mod tests {
    use std::sync::{Arc, Mutex};

    use ports_inbound::{
        DiscoverReviewCandidatesPort, DiscoverReviewCandidatesRequest, ReviewApplicationError,
    };
    use ports_outbound::{ReviewModelError, ReviewModelPort};
    use services::DiscoverReviewCandidatesService;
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

    fn service(
        response: ReviewModelResponse,
        requests: &Arc<Mutex<Vec<ReviewModelRequest>>>,
    ) -> DiscoverReviewCandidatesService {
        DiscoverReviewCandidatesService::new(Box::new(RecordingReviewModel {
            requests: Arc::clone(requests),
            response,
        }))
    }

    #[test]
    fn discovers_candidates_with_repository_and_criteria_context() {
        let requests = Arc::new(Mutex::new(Vec::new()));
        let service = service(
            ReviewModelResponse::text("{\"candidates\":[1]}".to_owned()),
            &requests,
        );
        let request = DiscoverReviewCandidatesRequest::new(
            "gbrennon/demiurge".to_owned(),
            "{\"state\":\"open\"}".to_owned(),
        );

        let response = service
            .execute(request)
            .expect("candidate discovery succeeds");

        assert_eq!(response.candidates_json(), "{\"candidates\":[1]}");
        let prompt = requests
            .lock()
            .expect("request storage should not be poisoned")[0]
            .prompt()
            .to_owned();
        assert!(prompt.contains("gbrennon/demiurge"));
        assert!(prompt.contains("{\"state\":\"open\"}"));
    }

    #[test]
    fn rejects_a_completion_that_did_not_stop_normally() {
        let requests = Arc::new(Mutex::new(Vec::new()));
        let service = service(
            ReviewModelResponse::new(Some("partial".to_owned()), "length".to_owned()),
            &requests,
        );
        let request =
            DiscoverReviewCandidatesRequest::new("gbrennon/demiurge".to_owned(), "{}".to_owned());

        let error = service
            .execute(request)
            .expect_err("non-stopped completion must fail");

        assert!(matches!(
            error,
            ReviewApplicationError::InvalidCompletion(message)
                if message == "Review model completion did not stop normally"
        ));
    }
}
