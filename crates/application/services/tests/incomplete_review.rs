mod tests {
    use ports_inbound::{ReviewApplicationError, ReviewPort, ReviewRequest};
    use ports_outbound::{ReviewModelError, ReviewModelPort};
    use services::ReviewService;
    use value_objects::{ReviewModelRequest, ReviewModelResponse};

    struct TruncatedReviewModel;

    impl ReviewModelPort for TruncatedReviewModel {
        fn request_completion(
            &self,
            _request: ReviewModelRequest,
        ) -> Result<ReviewModelResponse, ReviewModelError> {
            Ok(ReviewModelResponse::new(
                Some("partial review".to_owned()),
                "length".to_owned(),
            ))
        }
    }

    #[test]
    fn rejects_length_terminated_completion() {
        let service = ReviewService::new(Box::new(TruncatedReviewModel));
        let request = ReviewRequest::new(
            "gbrennon/demiurge".to_owned(),
            17,
            "Review".to_owned(),
            "diff".to_owned(),
        );

        assert_eq!(
            service.execute(request),
            Err(ReviewApplicationError::InvalidCompletion(
                "Review model completion did not stop normally".to_owned(),
            ))
        );
    }
}
