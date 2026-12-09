mod tests {
    use clap::Parser;
    use demiurge_application::{ReviewPort, ReviewRequest, ReviewResponse};
    use demiurge_presentation_cli::Cli;

    struct RecordingReviewPort {
        response: String,
        request: std::cell::RefCell<Option<ReviewRequest>>,
    }

    impl RecordingReviewPort {
        fn returning(response: &str) -> Self {
            Self {
                response: response.to_owned(),
                request: std::cell::RefCell::new(None),
            }
        }

        fn request(&self) -> ReviewRequest {
            self.request
                .borrow()
                .clone()
                .expect("port should receive a request")
        }
    }

    impl ReviewPort for RecordingReviewPort {
        fn execute(
            &self,
            request: ReviewRequest,
        ) -> Result<ReviewResponse, demiurge_application::ReviewApplicationError> {
            *self.request.borrow_mut() = Some(request);
            Ok(ReviewResponse::new(self.response.clone()))
        }
    }

    #[test]
    fn parses_review_arguments() {
        let cli = Cli::try_parse_from([
            "demiurge",
            "review",
            "--repository",
            "acme/demo",
            "--pull-request",
            "7",
            "--title",
            "Improve review",
            "--diff",
            "@@ -1 +1 @@",
        ])
        .expect("valid review arguments");

        let review = cli.review();
        assert_eq!(review.repository(), "acme/demo");
        assert_eq!(review.pull_request(), 7);
    }

    #[test]
    fn executes_review_through_injected_port() {
        let port = RecordingReviewPort::returning("approved");
        let output = Cli::run_review(
            [
                "demiurge".to_owned(),
                "review".to_owned(),
                "--repository".to_owned(),
                "acme/demo".to_owned(),
                "--pull-request".to_owned(),
                "7".to_owned(),
                "--title".to_owned(),
                "Improve review".to_owned(),
                "--diff".to_owned(),
                "@@ -1 +1 @@".to_owned(),
            ],
            &port,
        )
        .expect("review should succeed");

        assert_eq!(output, "approved\n");
        assert_eq!(port.request().pull_request_number(), 7);
    }
}
