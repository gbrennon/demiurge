diesel::table! {
    git_host_credentials (provider, repository) {
        provider -> Text,
        repository -> Nullable<Text>,
        ciphertext -> Binary,
    }
}
