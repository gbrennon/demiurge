diesel::table! {
    git_host_credentials (provider, repository) {
        provider -> Text,
        repository -> Nullable<Text>,
        ciphertext -> Binary,
    }
}
diesel::table! {
    daemon_repositories (repository) {
        repository -> Text,
    }
}

diesel::table! {
    daemon_webhook_deliveries (delivery_id) {
        delivery_id -> Text,
        repository -> Text,
        action -> Text,
        status -> Text,
        error -> Nullable<Text>,
    }
}
