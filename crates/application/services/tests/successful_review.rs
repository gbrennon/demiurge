mod tests {
    use ports_inbound::{ReviewPort, ReviewRequest};
    use ports_outbound::{ReviewModelError, ReviewModelPort};
    use services::ReviewService;
    use value_objects::{ReviewModelRequest, ReviewModelResponse};

    struct SuccessfulReviewModel;

    impl ReviewModelPort for SuccessfulReviewModel {
        fn request_completion(
            &self,
            _request: ReviewModelRequest,
        ) -> Result<ReviewModelResponse, ReviewModelError> {
            Ok(ReviewModelResponse::text(
                "No blocking findings.".to_owned(),
            ))
        }
    }

    #[test]
    fn returns_the_review_model_review() {
        let service = ReviewService::new(Box::new(SuccessfulReviewModel));
        let request = ReviewRequest::new(
            "gbrennon/demiurge".to_owned(),
            17,
            "Add application review service".to_owned(),
            "+++ b/src/review.rs\n+pub fn review() {}".to_owned(),
        );

        let response = service
            .execute(request)
            .expect("successful review-model response should be returned");

        assert_eq!(response.content(), "No blocking findings.");
    }
}
