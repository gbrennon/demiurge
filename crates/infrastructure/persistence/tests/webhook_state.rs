#[cfg(test)]
mod tests {
    use diesel::prelude::*;
    use diesel::sqlite::SqliteConnection;
    use persistence::credentials_schema::daemon_webhook_deliveries::dsl as deliveries;
    use persistence::SqliteWebhookStateStore;
    use ports_outbound::WebhookStatePort;
    use tempfile::TempDir;
    use value_objects::{
        NonEmptyText, RepositoryPath, WebhookDeliveryClaim, WebhookRepositoryStatus,
    };

    fn database_path(directory: &TempDir) -> std::path::PathBuf {
        directory.path().join("webhook-state.sqlite")
    }

    fn open_store(directory: &TempDir) -> SqliteWebhookStateStore {
        SqliteWebhookStateStore::open(database_path(directory)).expect("store opens")
    }

    fn repository(value: &str) -> RepositoryPath {
        RepositoryPath::new(value).expect("repository path is valid")
    }

    fn text(value: &str) -> NonEmptyText {
        NonEmptyText::new(value).expect("text is valid")
    }

    fn assert_configured(store: &SqliteWebhookStateStore, value: &str, expected: bool) {
        let status = store
            .is_configured(&repository(value))
            .expect("lookup succeeds");
        let actual = status == WebhookRepositoryStatus::Configured;
        assert_eq!(actual, expected);
    }

    #[test]
    fn synchronizes_repositories_and_persists_them_across_reopen() {
        let directory = TempDir::new().expect("temporary directory creates");
        let store = open_store(&directory);
        store
            .synchronize_repositories(vec![repository("acme/demo"), repository("octo/tools")])
            .expect("repositories synchronize");
        drop(store);

        let reopened = open_store(&directory);
        assert_configured(&reopened, "acme/demo", true);
        assert_configured(&reopened, "octo/tools", true);
        assert_configured(&reopened, "acme/missing", false);
    }

    #[test]
    fn repository_matching_is_exact() {
        let directory = TempDir::new().expect("temporary directory creates");
        let store = open_store(&directory);
        store
            .synchronize_repositories(vec![repository("acme/demo")])
            .expect("repositories synchronize");

        assert_configured(&store, "acme/demo", true);
        assert_configured(&store, "acme/demo-extra", false);
        assert_configured(&store, "other/acme/demo", false);
    }

    #[test]
    fn completed_delivery_is_not_claimed_twice() {
        let directory = TempDir::new().expect("temporary directory creates");
        let store = open_store(&directory);

        assert_eq!(
            store
                .begin_delivery(
                    &text("delivery-1"),
                    &repository("acme/demo"),
                    &text("opened")
                )
                .expect("delivery starts"),
            WebhookDeliveryClaim::Accepted
        );
        store
            .complete_delivery(&text("delivery-1"))
            .expect("delivery completes");

        assert_eq!(
            store
                .begin_delivery(
                    &text("delivery-1"),
                    &repository("acme/demo"),
                    &text("opened")
                )
                .expect("duplicate delivery checks"),
            WebhookDeliveryClaim::AlreadyCompleted
        );
    }

    #[test]
    fn processing_delivery_is_not_claimed_concurrently() {
        let directory = TempDir::new().expect("temporary directory creates");
        let store = open_store(&directory);

        assert_eq!(
            store
                .begin_delivery(
                    &text("delivery-processing"),
                    &repository("acme/demo"),
                    &text("opened"),
                )
                .expect("delivery starts"),
            WebhookDeliveryClaim::Accepted
        );
        assert_eq!(
            store
                .begin_delivery(
                    &text("delivery-processing"),
                    &repository("acme/demo"),
                    &text("opened"),
                )
                .expect("duplicate delivery checks"),
            WebhookDeliveryClaim::AlreadyCompleted
        );
    }

    #[test]
    fn failed_delivery_can_be_claimed_for_retry() {
        let directory = TempDir::new().expect("temporary directory creates");
        let store = open_store(&directory);

        store
            .begin_delivery(
                &text("delivery-retry"),
                &repository("acme/demo"),
                &text("opened"),
            )
            .expect("delivery starts");
        store
            .fail_delivery(&text("delivery-retry"), &text("review failed"))
            .expect("delivery failure persists");

        let mut connection = SqliteConnection::establish(
            database_path(&directory)
                .to_str()
                .expect("database path should be UTF-8"),
        )
        .expect("database opens");
        let failed_state = deliveries::daemon_webhook_deliveries
            .filter(deliveries::delivery_id.eq("delivery-retry"))
            .select((deliveries::status, deliveries::error))
            .first::<(String, Option<String>)>(&mut connection)
            .expect("failed delivery is queryable");
        assert_eq!(
            failed_state,
            ("failed".to_owned(), Some("review failed".to_owned()))
        );

        assert_eq!(
            store
                .begin_delivery(
                    &text("delivery-retry"),
                    &repository("acme/demo"),
                    &text("opened")
                )
                .expect("failed delivery retries"),
            WebhookDeliveryClaim::Accepted
        );
        store
            .complete_delivery(&text("delivery-retry"))
            .expect("retried delivery completes");
        let completed_state = deliveries::daemon_webhook_deliveries
            .filter(deliveries::delivery_id.eq("delivery-retry"))
            .select((deliveries::status, deliveries::error))
            .first::<(String, Option<String>)>(&mut connection)
            .expect("completed delivery is queryable");
        assert_eq!(completed_state, ("completed".to_owned(), None));
        assert_eq!(
            store
                .begin_delivery(
                    &text("delivery-retry"),
                    &repository("acme/demo"),
                    &text("opened")
                )
                .expect("completed retry checks"),
            WebhookDeliveryClaim::AlreadyCompleted
        );
    }

    #[test]
    fn removing_repository_preserves_delivery_history() {
        let directory = TempDir::new().expect("temporary directory creates");
        let store = open_store(&directory);
        store
            .synchronize_repositories(vec![repository("acme/demo")])
            .expect("repositories synchronize");
        store
            .begin_delivery(
                &text("delivery-history"),
                &repository("acme/demo"),
                &text("opened"),
            )
            .expect("delivery starts");
        store
            .complete_delivery(&text("delivery-history"))
            .expect("delivery completes");

        store
            .synchronize_repositories(vec![])
            .expect("repository removal synchronizes");
        assert_configured(&store, "acme/demo", false);
        assert_eq!(
            store
                .begin_delivery(
                    &text("delivery-history"),
                    &repository("acme/demo"),
                    &text("opened"),
                )
                .expect("delivery history remains"),
            WebhookDeliveryClaim::AlreadyCompleted
        );
    }

    #[test]
    fn missing_delivery_updates_return_state_errors() {
        let directory = TempDir::new().expect("temporary directory creates");
        let store = open_store(&directory);

        let completion_error = store
            .complete_delivery(&text("missing"))
            .expect_err("missing completion must fail");
        assert!(!completion_error.message().is_empty());

        let failure_error = store
            .fail_delivery(&text("missing"), &text("failed"))
            .expect_err("missing failure must fail");
        assert!(!failure_error.message().is_empty());
    }
}
