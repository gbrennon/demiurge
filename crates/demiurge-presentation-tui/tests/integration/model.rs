mod tests {
    use demiurge_application::{ReviewApplicationError, ReviewPort, ReviewRequest, ReviewResponse};
    use demiurge_presentation_tui::{TuiModel, TuiStatus};
    use std::cell::RefCell;

    struct FixedReviewPort {
        result: Result<ReviewResponse, ReviewApplicationError>,
    }

    impl ReviewPort for FixedReviewPort {
        fn execute(
            &self,
            _request: ReviewRequest,
        ) -> Result<ReviewResponse, ReviewApplicationError> {
            self.result.clone()
        }
    }

    #[test]
    fn submit_stores_review_response() {
        let model = RefCell::new(TuiModel::new("acme/demo", 7, "Improve review", "diff"));
        let port = FixedReviewPort {
            result: Ok(ReviewResponse::new("approved".to_owned())),
        };

        model.borrow().submit(&port);

        assert_eq!(
            model.borrow().status(),
            TuiStatus::Response("approved".to_owned())
        );
    }

    #[test]
    fn submit_stores_application_error() {
        let model = RefCell::new(TuiModel::new("acme/demo", 7, "Improve review", "diff"));
        let port = FixedReviewPort {
            result: Err(ReviewApplicationError::InvalidCompletion(
                "failed".to_owned(),
            )),
        };

        model.borrow().submit(&port);

        assert_eq!(
            model.borrow().status(),
            TuiStatus::Error("InvalidCompletion(\"failed\")".to_owned())
        );
    }
}
