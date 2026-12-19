mod tests {
    use std::sync::{Arc, Mutex};

    use ports_inbound::{PlanReviewPort, PlanReviewRequest, ReviewApplicationError};
    use ports_outbound::{ReviewModelError, ReviewModelPort};
    use services::PlanReviewService;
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
    ) -> PlanReviewService {
        PlanReviewService::new(Box::new(RecordingReviewModel {
            requests: Arc::clone(requests),
            response,
        }))
    }

    #[test]
    fn plans_review_with_candidate_and_policy_context() {
        let requests = Arc::new(Mutex::new(Vec::new()));
        let service = service(
            ReviewModelResponse::text("{\"steps\":[\"inspect\"]}".to_owned()),
            &requests,
        );
        let request = PlanReviewRequest::new(
            "{\"candidate\":1}".to_owned(),
            "{\"max_agents\":2}".to_owned(),
        );

        let response = service.execute(request).expect("review planning succeeds");

        assert_eq!(response.plan_json(), "{\"steps\":[\"inspect\"]}");
        let prompt = requests
            .lock()
            .expect("request storage should not be poisoned")[0]
            .prompt()
            .to_owned();
        assert!(prompt.contains("{\"candidate\":1}"));
        assert!(prompt.contains("{\"max_agents\":2}"));
    }

    #[test]
    fn rejects_a_stopped_completion_without_text() {
        let requests = Arc::new(Mutex::new(Vec::new()));
        let service = service(ReviewModelResponse::new(None, "stop".to_owned()), &requests);
        let request = PlanReviewRequest::new("{}".to_owned(), "{}".to_owned());

        let error = service
            .execute(request)
            .expect_err("completion without text must fail");

        assert!(matches!(
            error,
            ReviewApplicationError::InvalidCompletion(message)
                if message == "Review model completion did not contain text"
        ));
    }
}
