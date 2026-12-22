#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use ports_inbound::{
        PlatformReviewPort, PlatformReviewRequest, PlatformReviewResponse, ReviewApplicationError,
        WebhookReviewPort, WebhookReviewRequest, WebhookReviewStatus,
    };
    use ports_outbound::{WebhookStateError, WebhookStatePort};
    use services::WebhookReviewService;
    use value_objects::{
        NonEmptyText, RepositoryPath, WebhookDeliveryClaim, WebhookRepositoryStatus,
        WebhookStateMutation,
    };

    struct FakePlatformReviewPort {
        calls: Arc<Mutex<usize>>,
        fail_first: Arc<Mutex<bool>>,
    }

    impl PlatformReviewPort for FakePlatformReviewPort {
        fn execute(
            &self,
            _request: PlatformReviewRequest,
        ) -> Result<PlatformReviewResponse, ReviewApplicationError> {
            *self.calls.lock().expect("calls lock is available") += 1;
            let mut fail_first = self.fail_first.lock().expect("failure lock is available");
            if *fail_first {
                *fail_first = false;
                return Err(ReviewApplicationError::Workflow(
                    "downstream failed".to_owned(),
                ));
            }
            Ok(PlatformReviewResponse::new("reviewed".to_owned()))
        }
    }

    struct FakeWebhookStatePort {
        configured: bool,
        claim: WebhookDeliveryClaim,
        completed: Arc<Mutex<usize>>,
        failed: Arc<Mutex<usize>>,
    }

    impl WebhookStatePort for FakeWebhookStatePort {
        fn synchronize_repositories(
            &self,
            _repositories: Vec<RepositoryPath>,
        ) -> Result<WebhookStateMutation, WebhookStateError> {
            Ok(WebhookStateMutation::new())
        }

        fn is_configured(
            &self,
            _repository: &RepositoryPath,
        ) -> Result<WebhookRepositoryStatus, WebhookStateError> {
            Ok(if self.configured {
                WebhookRepositoryStatus::Configured
            } else {
                WebhookRepositoryStatus::Unconfigured
            })
        }

        fn begin_delivery(
            &self,
            _delivery_id: &NonEmptyText,
            _repository: &RepositoryPath,
            _action: &NonEmptyText,
        ) -> Result<WebhookDeliveryClaim, WebhookStateError> {
            Ok(self.claim)
        }

        fn complete_delivery(
            &self,
            _delivery_id: &NonEmptyText,
        ) -> Result<WebhookStateMutation, WebhookStateError> {
            *self.completed.lock().expect("completed lock is available") += 1;
            Ok(WebhookStateMutation::new())
        }

        fn fail_delivery(
            &self,
            _delivery_id: &NonEmptyText,
            _error: &NonEmptyText,
        ) -> Result<WebhookStateMutation, WebhookStateError> {
            *self.failed.lock().expect("failed lock is available") += 1;
            Ok(WebhookStateMutation::new())
        }
    }

    struct Fixture {
        service: WebhookReviewService,
        calls: Arc<Mutex<usize>>,
        completed: Arc<Mutex<usize>>,
        failed: Arc<Mutex<usize>>,
    }

    fn fixture(configured: bool, claim: WebhookDeliveryClaim, fail_first: bool) -> Fixture {
        let calls = Arc::new(Mutex::new(0));
        let completed = Arc::new(Mutex::new(0));
        let failed = Arc::new(Mutex::new(0));
        Fixture {
            service: WebhookReviewService::new(
                Box::new(FakePlatformReviewPort {
                    calls: Arc::clone(&calls),
                    fail_first: Arc::new(Mutex::new(fail_first)),
                }),
                Box::new(FakeWebhookStatePort {
                    configured,
                    claim,
                    completed: Arc::clone(&completed),
                    failed: Arc::clone(&failed),
                }),
            ),
            calls,
            completed,
            failed,
        }
    }

    fn request(action: &str) -> WebhookReviewRequest {
        WebhookReviewRequest::new(
            "delivery-1".to_owned(),
            action.to_owned(),
            "acme/demo".to_owned(),
            42,
        )
    }

    #[test]
    fn configured_opened_review_invokes_platform_once() {
        let fixture = fixture(true, WebhookDeliveryClaim::Accepted, false);

        let response = fixture
            .service
            .execute(request("opened"))
            .expect("webhook review succeeds");

        assert_eq!(response.status(), WebhookReviewStatus::Reviewed);
        assert_eq!(*fixture.calls.lock().expect("calls lock is available"), 1);
        assert_eq!(
            *fixture
                .completed
                .lock()
                .expect("completed lock is available"),
            1
        );
    }

    #[test]
    fn duplicate_completed_delivery_does_not_invoke_platform() {
        let fixture = fixture(true, WebhookDeliveryClaim::AlreadyCompleted, false);

        let response = fixture
            .service
            .execute(request("opened"))
            .expect("duplicate is ignored");

        assert_eq!(response.status(), WebhookReviewStatus::Ignored);
        assert_eq!(*fixture.calls.lock().expect("calls lock is available"), 0);
    }

    #[test]
    fn unconfigured_and_unsupported_requests_are_ignored() {
        let unconfigured = fixture(false, WebhookDeliveryClaim::Accepted, false);
        let unsupported = fixture(true, WebhookDeliveryClaim::Accepted, false);

        assert_eq!(
            unconfigured
                .service
                .execute(request("opened"))
                .expect("unconfigured is ignored")
                .status(),
            WebhookReviewStatus::Ignored
        );
        assert_eq!(
            unsupported
                .service
                .execute(request("closed"))
                .expect("unsupported action is ignored")
                .status(),
            WebhookReviewStatus::Ignored
        );
        assert_eq!(
            *unconfigured.calls.lock().expect("calls lock is available"),
            0
        );
        assert_eq!(
            *unsupported.calls.lock().expect("calls lock is available"),
            0
        );
    }

    #[test]
    fn failed_delivery_is_retried_on_next_request() {
        let fixture = fixture(true, WebhookDeliveryClaim::Accepted, true);

        assert!(fixture.service.execute(request("opened")).is_err());
        let response = fixture
            .service
            .execute(request("opened"))
            .expect("retry succeeds");

        assert_eq!(response.status(), WebhookReviewStatus::Reviewed);
        assert_eq!(*fixture.calls.lock().expect("calls lock is available"), 2);
        assert_eq!(*fixture.failed.lock().expect("failed lock is available"), 1);
        assert_eq!(
            *fixture
                .completed
                .lock()
                .expect("completed lock is available"),
            1
        );
    }
}
