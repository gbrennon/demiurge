mod tests {
    use ports_inbound::{ReviewApplicationError, ReviewPort, ReviewRequest};
    use ports_outbound::{ReviewModelError, ReviewModelPort};
    use services::ReviewService;
    use value_objects::{ReviewModelRequest, ReviewModelResponse};

    struct FailingReviewModel;

    impl ReviewModelPort for FailingReviewModel {
        fn request_completion(
            &self,
            _request: ReviewModelRequest,
        ) -> Result<ReviewModelResponse, ReviewModelError> {
            Err(ReviewModelError::Provider(
                "provider unavailable".to_owned(),
            ))
        }
    }

    #[test]
    fn preserves_review_model_failures() {
        let service = ReviewService::new(Box::new(FailingReviewModel));
        let request = ReviewRequest::new(
            "gbrennon/demiurge".to_owned(),
            17,
            "Review".to_owned(),
            "diff".to_owned(),
        );

        let error = service
            .execute(request)
            .expect_err("review model failure should be returned");

        assert_eq!(
            error,
            ReviewApplicationError::ReviewModel(ReviewModelError::Provider(
                "provider unavailable".to_owned(),
            ))
        );
    }
}
