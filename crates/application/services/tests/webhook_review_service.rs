#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use aggregates::PullRequest;
    use ports_inbound::{
        ReviewApplicationError, ReviewRequest, ReviewResponse, WebhookReviewPort,
        WebhookReviewRequest, WebhookReviewStatus,
    };
    use ports_outbound::{PullRequestError, PullRequestPort, WebhookStateError, WebhookStatePort};
    use services::{ReviewExecutor, WebhookReviewService};
    use value_objects::{
        BranchName, CommitSha, NonEmptyText, PullRequestId, RepositoryOperationResult,
        RepositoryPath, WebhookDeliveryClaim, WebhookRepositoryStatus, WebhookStateMutation,
    };

    type PublishedComments = Arc<Mutex<Vec<String>>>;
    type CompletedDeliveries = Arc<Mutex<usize>>;

    struct FakeReviewPort;

    impl ReviewExecutor for FakeReviewPort {
        fn execute_review(
            &self,
            _request: ReviewRequest,
        ) -> Result<ReviewResponse, ReviewApplicationError> {
            Ok(ReviewResponse::new("review body".to_owned()))
        }
    }

    struct FakePullRequestPort {
        published: Arc<Mutex<Vec<String>>>,
    }

    impl PullRequestPort for FakePullRequestPort {
        fn fetch_pull_request(
            &self,
            _owner: &NonEmptyText,
            _repository: &NonEmptyText,
            _number: &PullRequestId,
        ) -> Result<PullRequest, PullRequestError> {
            Ok(PullRequest::new(
                PullRequestId::new("1").expect("id is valid"),
                NonEmptyText::new("Add webhook review").expect("title is valid"),
                BranchName::new("feature/webhook").expect("branch is valid"),
                BranchName::new("main").expect("branch is valid"),
                CommitSha::new("abc123").expect("commit is valid"),
            ))
        }

        fn fetch_pull_request_diff(
            &self,
            _owner: &NonEmptyText,
            _repository: &NonEmptyText,
            _number: &PullRequestId,
        ) -> Result<RepositoryOperationResult, PullRequestError> {
            Ok(RepositoryOperationResult::new(
                Some(0),
                "diff".to_owned(),
                String::new(),
            ))
        }

        fn publish_review_comment(
            &self,
            _owner: &NonEmptyText,
            repository: &NonEmptyText,
            number: &PullRequestId,
            _body: &NonEmptyText,
        ) -> Result<NonEmptyText, PullRequestError> {
            self.published
                .lock()
                .expect("published lock is available")
                .push(format!("{}/{}", repository.as_str(), number.as_str()));
            Ok(NonEmptyText::new("comment-1").expect("comment id is valid"))
        }
    }

    struct FakeWebhookStatePort {
        configured: bool,
        claim: WebhookDeliveryClaim,
        completed: Arc<Mutex<usize>>,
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
            Ok(WebhookStateMutation::new())
        }
    }

    fn service(
        configured: bool,
        claim: WebhookDeliveryClaim,
    ) -> (WebhookReviewService, PublishedComments, CompletedDeliveries) {
        let published = Arc::new(Mutex::new(Vec::new()));
        let completed = Arc::new(Mutex::new(0));
        (
            WebhookReviewService::new(
                Box::new(FakeReviewPort),
                Box::new(FakePullRequestPort {
                    published: Arc::clone(&published),
                }),
                Box::new(FakeWebhookStatePort {
                    configured,
                    claim,
                    completed: Arc::clone(&completed),
                }),
            ),
            published,
            completed,
        )
    }

    fn request() -> WebhookReviewRequest {
        WebhookReviewRequest::new(
            "delivery-1".to_owned(),
            "opened".to_owned(),
            "acme/demo".to_owned(),
            42,
        )
    }

    #[test]
    fn reviews_configured_webhook_and_completes_delivery() {
        let (service, published, completed) = service(true, WebhookDeliveryClaim::Accepted);

        let response = service.execute(request()).expect("webhook review succeeds");

        assert_eq!(response.status(), WebhookReviewStatus::Reviewed);
        assert_eq!(
            published
                .lock()
                .expect("published lock is available")
                .as_slice(),
            ["demo/42"]
        );
        assert_eq!(*completed.lock().expect("completed lock is available"), 1);
    }

    #[test]
    fn ignores_unconfigured_repository() {
        let (service, published, completed) = service(false, WebhookDeliveryClaim::Accepted);

        let response = service.execute(request()).expect("webhook is ignored");

        assert_eq!(response.status(), WebhookReviewStatus::Ignored);
        assert!(
            published
                .lock()
                .expect("published lock is available")
                .is_empty()
        );
        assert_eq!(*completed.lock().expect("completed lock is available"), 0);
    }

    #[test]
    fn ignores_already_claimed_delivery() {
        let (service, published, completed) = service(true, WebhookDeliveryClaim::AlreadyCompleted);

        let response = service.execute(request()).expect("duplicate is ignored");

        assert_eq!(response.status(), WebhookReviewStatus::Ignored);
        assert!(
            published
                .lock()
                .expect("published lock is available")
                .is_empty()
        );
        assert_eq!(*completed.lock().expect("completed lock is available"), 0);
    }
}
