mod tests {
    use clap::Parser;
    use cli::Cli;
    use ports_inbound::{
        PlatformReviewPort, PlatformReviewRequest, PlatformReviewResponse, ReviewApplicationError,
    };
    use std::cell::RefCell;

    struct RecordingPlatformReviewPort {
        response: String,
        request: RefCell<Option<(String, u64)>>,
    }

    impl RecordingPlatformReviewPort {
        fn returning(response: &str) -> Self {
            Self {
                response: response.to_owned(),
                request: RefCell::new(None),
            }
        }
    }

    impl PlatformReviewPort for RecordingPlatformReviewPort {
        fn execute(
            &self,
            request: PlatformReviewRequest,
        ) -> Result<PlatformReviewResponse, ReviewApplicationError> {
            *self.request.borrow_mut() = Some((
                request.repository().to_owned(),
                request.pull_request_number(),
            ));
            Ok(PlatformReviewResponse::new(self.response.clone()))
        }
    }

    #[test]
    fn parses_platform_review_arguments() {
        let cli = Cli::try_parse_from([
            "demiurge",
            "platform-review",
            "--repository",
            "acme/demo",
            "--pull-request",
            "7",
        ])
        .expect("valid platform review arguments");

        let review = cli.platform_review();
        assert_eq!(review.repository(), "acme/demo");
        assert_eq!(review.pull_request(), 7);
    }

    #[test]
    fn executes_platform_review_through_injected_port() {
        let port = RecordingPlatformReviewPort::returning("published");
        let output = Cli::run_platform_review(
            [
                "demiurge".to_owned(),
                "platform-review".to_owned(),
                "--repository".to_owned(),
                "acme/demo".to_owned(),
                "--pull-request".to_owned(),
                "7".to_owned(),
            ],
            &port,
        )
        .expect("platform review should succeed");

        assert_eq!(output, "published\n");
        assert_eq!(*port.request.borrow(), Some(("acme/demo".to_owned(), 7)));
    }
}
