mod tests {
    use ports_inbound::{
        GeneratePullRequestReview, PublishPullRequestReview, PullRequestFetched,
        PullRequestReviewGenerated, PullRequestReviewPublished, ReviewPullRequest,
    };

    struct PlatformReviewMessages;

    impl PlatformReviewMessages {
        fn review_command_preserves_platform_request(&self) {
            let command = ReviewPullRequest::new("acme/demo".to_owned(), 7);

            assert_eq!(command.repository(), "acme/demo");
            assert_eq!(command.pull_request_number(), 7);
        }

        fn fetched_event_preserves_review_input(&self) {
            let event = PullRequestFetched::new(
                "acme/demo".to_owned(),
                7,
                "Improve review".to_owned(),
                "diff".to_owned(),
            );

            assert_eq!(event.repository(), "acme/demo");
            assert_eq!(event.pull_request_number(), 7);
            assert_eq!(event.title(), "Improve review");
            assert_eq!(event.diff(), "diff");
        }

        fn generated_event_preserves_review_body(&self) {
            let event =
                PullRequestReviewGenerated::new("acme/demo".to_owned(), 7, "review".to_owned());

            assert_eq!(event.repository(), "acme/demo");
            assert_eq!(event.pull_request_number(), 7);
            assert_eq!(event.body(), "review");
        }

        fn workflow_messages_preserve_body(&self) {
            let command = GeneratePullRequestReview::new(
                "acme/demo".to_owned(),
                7,
                "Title".to_owned(),
                "diff".to_owned(),
            );
            assert_eq!(command.diff(), "diff");

            let command =
                PublishPullRequestReview::new("acme/demo".to_owned(), 7, "review".to_owned());
            assert_eq!(command.body(), "review");

            let event =
                PullRequestReviewPublished::new("acme/demo".to_owned(), 7, "review".to_owned());
            assert_eq!(event.body(), "review");
        }
    }

    #[test]
    fn review_command_preserves_platform_request() {
        PlatformReviewMessages.review_command_preserves_platform_request();
    }

    #[test]
    fn fetched_event_preserves_review_input() {
        PlatformReviewMessages.fetched_event_preserves_review_input();
    }

    #[test]
    fn generated_event_preserves_review_body() {
        PlatformReviewMessages.generated_event_preserves_review_body();
    }

    #[test]
    fn workflow_commands_and_published_event_preserve_body() {
        PlatformReviewMessages.workflow_messages_preserve_body();
    }
}
