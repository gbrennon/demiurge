mod tests {
    use demiurge_application::{ReviewApplicationError, ReviewPort, ReviewRequest, ReviewResponse};
    use demiurge_presentation_daemon::Daemon;
    use std::cell::RefCell;
    use std::io::Cursor;

    struct RecordingReviewPort {
        requests: RefCell<Vec<ReviewRequest>>,
    }

    impl RecordingReviewPort {
        fn new() -> Self {
            Self {
                requests: RefCell::new(Vec::new()),
            }
        }
    }

    impl ReviewPort for RecordingReviewPort {
        fn execute(
            &self,
            request: ReviewRequest,
        ) -> Result<ReviewResponse, ReviewApplicationError> {
            self.requests.borrow_mut().push(request);
            Ok(ReviewResponse::new("approved".to_owned()))
        }
    }

    #[test]
    fn serves_valid_line_and_emits_review_response() {
        let port = RecordingReviewPort::new();
        let daemon = Daemon::new(&port);
        let output = RefCell::new(Vec::new());

        daemon
            .run(
                Cursor::new("acme/demo\t7\tImprove review\t@@ -1 +1 @@\n"),
                |line| {
                    output.borrow_mut().push(line);
                    Ok(())
                },
            )
            .expect("daemon should process valid input");

        assert_eq!(&*output.borrow(), &["approved\n"]);
        assert_eq!(port.requests.borrow().len(), 1);
    }

    #[test]
    fn reports_malformed_line_without_calling_review_port() {
        let port = RecordingReviewPort::new();
        let daemon = Daemon::new(&port);
        let output = RefCell::new(Vec::new());

        daemon
            .run(Cursor::new("not-enough-fields\n"), |line| {
                output.borrow_mut().push(line);
                Ok(())
            })
            .expect("daemon should report malformed input");

        assert_eq!(
            &*output.borrow(),
            &["error: expected repository, number, title, and diff\n"]
        );
        assert!(port.requests.borrow().is_empty());
    }
}
