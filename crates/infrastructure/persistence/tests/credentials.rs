#[cfg(test)]
mod tests {
    use diesel::connection::SimpleConnection;
    use diesel::prelude::*;
    use diesel::sqlite::SqliteConnection;
    use diesel_migrations::MigrationHarness;
    use std::sync::{Arc, Barrier};
    use std::thread;
    use tempfile::TempDir;

    use persistence::credentials_schema::git_host_credentials::dsl as credentials;
    use persistence::{
        CredentialStorePortAdapter, EncryptedCredentialStore, MIGRATIONS, SqliteCipher,
    };
    use ports_outbound::{CredentialStoreError, CredentialStorePort};
    use value_objects::{NonEmptyText, RepositoryPath};

    const KEY: &str = "store encryption key";
    const WRONG_KEY: &str = "wrong encryption key";
    const PROVIDER: &str = "forgejo";
    const REPOSITORY: &str = "gbrennon/demiurge";
    const TOKEN: &str = "credential-token";
    const LEGACY_SCHEMA: &str = "\
        CREATE TABLE IF NOT EXISTS git_host_credentials (\
            provider TEXT NOT NULL,\
            repository TEXT,\
            ciphertext BLOB NOT NULL,\
            PRIMARY KEY (provider, repository)\
        )\
    ";

    fn database_path(directory: &TempDir) -> std::path::PathBuf {
        directory.path().join("credentials.sqlite")
    }

    fn database_connection(directory: &TempDir) -> SqliteConnection {
        let path = database_path(directory);
        let mut connection =
            SqliteConnection::establish(path.to_str().expect("database path should be UTF-8"))
                .expect("database opens");
        connection
            .run_pending_migrations(MIGRATIONS)
            .expect("database migrations run");
        connection
    }

    fn legacy_connection(directory: &TempDir) -> SqliteConnection {
        let path = database_path(directory);
        SqliteConnection::establish(path.to_str().expect("database path should be UTF-8"))
            .expect("database opens")
    }

    fn store_with_schema(directory: &TempDir, key: &str) -> EncryptedCredentialStore {
        EncryptedCredentialStore::open(database_path(directory), key).expect("store opens")
    }

    fn create_legacy_database(directory: &TempDir) {
        let mut connection = legacy_connection(directory);
        connection
            .batch_execute(LEGACY_SCHEMA)
            .expect("legacy schema creates");
    }

    fn insert_credential(
        directory: &TempDir,
        provider_name: &str,
        repository_name: Option<&str>,
        key: &str,
        token: &str,
    ) {
        let mut connection = database_connection(directory);
        let ciphertext = SqliteCipher::new(key).expect("valid key").encrypt(token);
        let repository = repository_name.map(str::to_owned);
        diesel::insert_into(credentials::git_host_credentials)
            .values((
                credentials::provider.eq(provider_name.to_owned()),
                credentials::repository.eq(repository),
                credentials::ciphertext.eq(ciphertext),
            ))
            .execute(&mut connection)
            .expect("credential inserts");
    }

    fn insert_legacy_credential(
        directory: &TempDir,
        provider_name: &str,
        repository_name: Option<&str>,
        key: &str,
        token: &str,
    ) {
        let mut connection = legacy_connection(directory);
        let ciphertext = SqliteCipher::new(key).expect("valid key").encrypt(token);
        let repository = repository_name.map(str::to_owned);
        diesel::insert_into(credentials::git_host_credentials)
            .values((
                credentials::provider.eq(provider_name.to_owned()),
                credentials::repository.eq(repository),
                credentials::ciphertext.eq(ciphertext),
            ))
            .execute(&mut connection)
            .expect("legacy credential inserts");
    }

    fn insert_corrupt_credential(directory: &TempDir) {
        let mut connection = database_connection(directory);
        diesel::insert_into(credentials::git_host_credentials)
            .values((
                credentials::provider.eq(PROVIDER.to_owned()),
                credentials::repository.eq(Some(REPOSITORY.to_owned())),
                credentials::ciphertext.eq(b"corrupt-ciphertext".to_vec()),
            ))
            .execute(&mut connection)
            .expect("credential inserts");
    }

    #[test]
    fn credential_store_port_stores_global_and_repository_credentials() {
        let directory = TempDir::new().expect("temporary directory");
        let store = Arc::new(store_with_schema(&directory, KEY));
        let port = CredentialStorePortAdapter::new(Arc::clone(&store));
        let provider = NonEmptyText::new(PROVIDER).expect("provider");
        let global_token = NonEmptyText::new(TOKEN).expect("global token");
        let repository = RepositoryPath::new(REPOSITORY).expect("repository");
        let repository_token = NonEmptyText::new("repository-token").expect("repository token");

        assert!(
            CredentialStorePort::store_credential(&port, &provider, None, &global_token,)
                .expect("global credential stores")
                .is_verified()
        );
        assert!(
            CredentialStorePort::store_credential(
                &port,
                &provider,
                Some(&repository),
                &repository_token,
            )
            .expect("repository credential stores")
            .is_verified()
        );

        assert_eq!(
            CredentialStorePort::get_credential(&port, &provider, None,)
                .expect("global credential reads through port")
                .map(|value| value.as_str().to_owned()),
            Some(TOKEN.to_owned())
        );
        assert_eq!(
            CredentialStorePort::get_credential(&port, &provider, Some(&repository),)
                .expect("repository credential reads through port")
                .map(|value| value.as_str().to_owned()),
            Some("repository-token".to_owned())
        );
    }

    /// Regression guard: scope replacement must be exercised through the outbound port.
    /// Empty raw-scope normalization is covered by the concrete-store test below.
    #[test]
    fn credential_store_port_replaces_existing_scope_and_normalizes_empty_scope() {
        let directory = TempDir::new().expect("temporary directory");
        let store = Arc::new(store_with_schema(&directory, KEY));
        let adapter = CredentialStorePortAdapter::new(Arc::clone(&store));
        let port: &dyn CredentialStorePort = &adapter;
        let provider = NonEmptyText::new(PROVIDER).expect("provider");
        let repository = RepositoryPath::new(REPOSITORY).expect("repository");
        let first_token = NonEmptyText::new("first").expect("first token");
        let replacement_token = NonEmptyText::new("replacement").expect("replacement token");

        CredentialStorePort::store_credential(port, &provider, Some(&repository), &first_token)
            .expect("repository credential stores");
        CredentialStorePort::store_credential(
            port,
            &provider,
            Some(&repository),
            &replacement_token,
        )
        .expect("repository replacement stores");

        assert_eq!(
            CredentialStorePort::get_credential(port, &provider, Some(&repository))
                .expect("repository credential reads through port")
                .map(|value| value.as_str().to_owned()),
            Some("replacement".to_owned())
        );
    }

    #[test]
    fn credential_store_port_replaces_existing_global_scope() {
        let directory = TempDir::new().expect("temporary directory");
        let store = Arc::new(store_with_schema(&directory, KEY));
        let port = CredentialStorePortAdapter::new(store);
        let provider = NonEmptyText::new(PROVIDER).expect("provider");
        let first = NonEmptyText::new("first-global").expect("first credential");
        let replacement = NonEmptyText::new("replacement-global").expect("replacement credential");

        CredentialStorePort::store_credential(&port, &provider, None, &first)
            .expect("first global credential stores");
        CredentialStorePort::store_credential(&port, &provider, None, &replacement)
            .expect("replacement global credential stores");

        assert_eq!(
            CredentialStorePort::get_credential(&port, &provider, None)
                .expect("global credential reads through port")
                .map(|value| value.as_str().to_owned()),
            Some("replacement-global".to_owned())
        );
    }

    #[test]
    fn credential_store_port_classifies_decryption_failures_as_invalid() {
        let directory = TempDir::new().expect("temporary directory");
        let _store = store_with_schema(&directory, KEY);
        insert_credential(&directory, PROVIDER, Some(REPOSITORY), KEY, TOKEN);
        let wrong_store = Arc::new(
            EncryptedCredentialStore::open(database_path(&directory), WRONG_KEY)
                .expect("wrong key still forms a valid cipher"),
        );
        let port = CredentialStorePortAdapter::new(wrong_store);
        let provider = NonEmptyText::new(PROVIDER).expect("provider");
        let repository = RepositoryPath::new(REPOSITORY).expect("repository");

        let error = CredentialStorePort::get_credential(&port, &provider, Some(&repository))
            .expect_err("wrong key must fail through the port");

        assert!(matches!(error, CredentialStoreError::Invalid(_)));
    }

    #[test]
    fn credential_store_port_returns_none_for_missing_credential() {
        let directory = TempDir::new().expect("temporary directory");
        let store = Arc::new(store_with_schema(&directory, KEY));
        let port = CredentialStorePortAdapter::new(store);
        let provider = NonEmptyText::new(PROVIDER).expect("provider");
        let repository = RepositoryPath::new(REPOSITORY).expect("repository");

        assert_eq!(
            CredentialStorePort::get_credential(&port, &provider, Some(&repository))
                .expect("missing credentials are a successful lookup"),
            None
        );
    }

    #[test]
    fn credential_store_port_requires_non_empty_credentials() {
        assert!(NonEmptyText::new("").is_err());
    }

    #[test]
    fn credential_store_port_falls_back_to_global_credential() {
        let directory = TempDir::new().expect("temporary directory");
        let store = Arc::new(store_with_schema(&directory, KEY));
        let port = CredentialStorePortAdapter::new(store);
        let provider = NonEmptyText::new(PROVIDER).expect("provider");
        let repository = RepositoryPath::new(REPOSITORY).expect("repository");
        let credential = NonEmptyText::new(TOKEN).expect("credential");

        CredentialStorePort::store_credential(&port, &provider, None, &credential)
            .expect("global credential stores");

        assert_eq!(
            CredentialStorePort::get_credential(&port, &provider, Some(&repository))
                .expect("repository lookup falls back to global credential")
                .map(|value| value.as_str().to_owned()),
            Some(TOKEN.to_owned())
        );
    }

    #[test]
    fn credential_store_port_supports_concurrent_access() {
        let directory = TempDir::new().expect("temporary directory");
        let store = Arc::new(store_with_schema(&directory, KEY));
        let barrier = Arc::new(Barrier::new(4));
        let handles = (0..4)
            .map(|index| {
                let store = Arc::clone(&store);
                let barrier = Arc::clone(&barrier);
                thread::spawn(move || {
                    let port = CredentialStorePortAdapter::new(store);
                    let provider = NonEmptyText::new(format!("forgejo-{index}")).expect("provider");
                    let repository = RepositoryPath::new(format!("gbrennon/repository-{index}"))
                        .expect("repository");
                    let credential =
                        NonEmptyText::new(format!("token-{index}")).expect("credential");

                    barrier.wait();
                    CredentialStorePort::store_credential(
                        &port,
                        &provider,
                        Some(&repository),
                        &credential,
                    )
                    .expect("concurrent credential stores");
                    CredentialStorePort::get_credential(&port, &provider, Some(&repository))
                        .expect("concurrent credential reads")
                        .map(|value| value.as_str().to_owned())
                })
            })
            .collect::<Vec<_>>();

        for (index, handle) in handles.into_iter().enumerate() {
            assert_eq!(
                handle.join().expect("concurrent worker joins"),
                Some(format!("token-{index}"))
            );
        }
    }

    #[test]
    fn stores_encrypted_credential_and_round_trips() {
        let directory = TempDir::new().expect("temporary directory");
        let store = store_with_schema(&directory, KEY);

        store
            .store(PROVIDER, Some(REPOSITORY), TOKEN)
            .expect("credential stores");

        assert_eq!(
            store
                .get(PROVIDER, Some(REPOSITORY))
                .expect("credential reads"),
            Some(TOKEN.to_owned())
        );

        let mut connection = database_connection(&directory);
        let ciphertext: Vec<u8> = credentials::git_host_credentials
            .filter(credentials::provider.eq(PROVIDER))
            .filter(credentials::repository.eq(Some(REPOSITORY.to_owned())))
            .select(credentials::ciphertext)
            .first(&mut connection)
            .expect("ciphertext reads");

        assert_ne!(ciphertext, TOKEN.as_bytes());
        assert!(!String::from_utf8_lossy(&ciphertext).contains(TOKEN));
    }

    /// Exercises the concrete raw-string API; the port-facing replacement test is separate.
    #[test]
    fn normalizes_empty_repository_scope_when_storing() {
        let directory = TempDir::new().expect("temporary directory");
        let store = store_with_schema(&directory, KEY);

        store
            .store(PROVIDER, None, "first-global-token")
            .expect("initial global credential stores");
        store
            .store(PROVIDER, Some(""), TOKEN)
            .expect("empty repository scope replaces global credential");

        assert_eq!(
            store
                .get(PROVIDER, Some(REPOSITORY))
                .expect("credential reads"),
            Some(TOKEN.to_owned())
        );
    }

    #[test]
    fn rejects_duplicate_provider_global_credentials() {
        let directory = TempDir::new().expect("temporary directory");
        let _store = store_with_schema(&directory, KEY);
        insert_credential(&directory, PROVIDER, None, KEY, TOKEN);

        let mut connection = database_connection(&directory);
        let ciphertext = SqliteCipher::new(KEY)
            .expect("valid key")
            .encrypt("second-token");
        let error = diesel::insert_into(credentials::git_host_credentials)
            .values((
                credentials::provider.eq(PROVIDER.to_owned()),
                credentials::repository.eq(None::<String>),
                credentials::ciphertext.eq(ciphertext),
            ))
            .execute(&mut connection)
            .expect_err("duplicate provider-global credentials must be rejected");

        assert!(matches!(
            error,
            diesel::result::Error::DatabaseError(
                diesel::result::DatabaseErrorKind::UniqueViolation,
                _,
            )
        ));
    }

    #[test]
    fn returns_repository_credential_before_provider_global_credential() {
        let directory = TempDir::new().expect("temporary directory");
        let store = store_with_schema(&directory, KEY);
        insert_credential(&directory, PROVIDER, None, KEY, "global-token");
        insert_credential(&directory, PROVIDER, Some(REPOSITORY), KEY, TOKEN);

        assert_eq!(
            store
                .get(PROVIDER, Some(REPOSITORY))
                .expect("credential reads"),
            Some(TOKEN.to_owned())
        );
    }

    #[test]
    fn returns_global_credential_when_repository_credential_is_absent() {
        let directory = TempDir::new().expect("temporary directory");
        let store = store_with_schema(&directory, KEY);
        insert_credential(&directory, PROVIDER, None, KEY, TOKEN);

        assert_eq!(
            store
                .get(PROVIDER, Some(REPOSITORY))
                .expect("credential reads"),
            Some(TOKEN.to_owned())
        );
    }

    #[test]
    fn returns_empty_repository_credential_as_global_credential() {
        let directory = TempDir::new().expect("temporary directory");
        // Legacy databases may encode global credentials with an empty repository.
        create_legacy_database(&directory);
        insert_legacy_credential(&directory, PROVIDER, Some(""), KEY, TOKEN);
        let store = store_with_schema(&directory, KEY);

        assert_eq!(
            store
                .get(PROVIDER, Some(REPOSITORY))
                .expect("credential reads"),
            Some(TOKEN.to_owned())
        );
    }

    #[test]
    fn normalizes_mixed_global_encodings_before_lookup() {
        let directory = TempDir::new().expect("temporary directory");
        create_legacy_database(&directory);
        insert_legacy_credential(&directory, PROVIDER, Some(""), KEY, "legacy-empty-token");
        insert_legacy_credential(&directory, PROVIDER, None, KEY, "canonical-null-token");
        let store = store_with_schema(&directory, KEY);

        assert_eq!(
            store
                .get(PROVIDER, Some(REPOSITORY))
                .expect("credential reads"),
            Some("canonical-null-token".to_owned())
        );

        let mut connection = database_connection(&directory);
        let (count, repository): (i64, Option<String>) = credentials::git_host_credentials
            .filter(credentials::provider.eq(PROVIDER))
            .select((
                diesel::dsl::count_star(),
                diesel::dsl::min(credentials::repository),
            ))
            .first(&mut connection)
            .expect("global credentials query");
        assert_eq!(count, 1);
        assert_eq!(repository, None);
        let ciphertext = SqliteCipher::new(KEY)
            .expect("valid key")
            .encrypt("replacement-token");
        let error = diesel::insert_into(credentials::git_host_credentials)
            .values((
                credentials::provider.eq(PROVIDER.to_owned()),
                credentials::repository.eq(Some(String::new())),
                credentials::ciphertext.eq(ciphertext),
            ))
            .execute(&mut connection)
            .expect_err("mixed global encodings must be rejected");
        assert!(matches!(
            error,
            diesel::result::Error::DatabaseError(
                diesel::result::DatabaseErrorKind::UniqueViolation,
                _,
            )
        ));
    }

    #[test]
    fn normalizes_duplicate_null_global_credentials_before_index_creation() {
        let directory = TempDir::new().expect("temporary directory");
        create_legacy_database(&directory);
        insert_legacy_credential(&directory, PROVIDER, None, KEY, "first-null-token");
        insert_legacy_credential(&directory, PROVIDER, None, KEY, "second-null-token");

        let store = store_with_schema(&directory, KEY);

        assert_eq!(
            store
                .get(PROVIDER, Some(REPOSITORY))
                .expect("credential reads"),
            Some("first-null-token".to_owned())
        );

        let mut connection = database_connection(&directory);
        let count: i64 = credentials::git_host_credentials
            .filter(credentials::provider.eq(PROVIDER))
            .filter(credentials::repository.is_null())
            .count()
            .get_result(&mut connection)
            .expect("global credentials query");
        assert_eq!(count, 1);
    }

    #[test]
    fn returns_none_when_no_credential_matches() {
        let directory = TempDir::new().expect("temporary directory");
        let store = store_with_schema(&directory, KEY);

        assert_eq!(
            store
                .get(PROVIDER, Some(REPOSITORY))
                .expect("credential reads"),
            None
        );
    }

    #[test]
    fn rejects_a_missing_key_without_revealing_it() {
        let directory = TempDir::new().expect("temporary directory");
        let error = match EncryptedCredentialStore::open(database_path(&directory), "") {
            Ok(_) => panic!("missing key must fail"),
            Err(error) => error,
        };

        let message = error.to_string();
        assert!(!message.contains(TOKEN));
        assert!(!message.contains(KEY));
    }

    #[test]
    fn rejects_a_wrong_key_without_revealing_the_key_or_token() {
        let directory = TempDir::new().expect("temporary directory");
        let store = store_with_schema(&directory, KEY);
        insert_credential(&directory, PROVIDER, Some(REPOSITORY), KEY, TOKEN);
        let wrong_store = EncryptedCredentialStore::open(database_path(&directory), WRONG_KEY)
            .expect("wrong key still forms a valid cipher");

        let error = match wrong_store.get(PROVIDER, Some(REPOSITORY)) {
            Ok(_) => panic!("wrong key must fail"),
            Err(error) => error,
        };
        let message = error.to_string();
        assert!(!message.contains(KEY));
        assert!(!message.contains(WRONG_KEY));
        assert!(!message.contains(TOKEN));
        drop(store);
    }

    #[test]
    fn rejects_corrupt_ciphertext_without_revealing_the_ciphertext() {
        let directory = TempDir::new().expect("temporary directory");
        let store = store_with_schema(&directory, KEY);
        insert_corrupt_credential(&directory);

        let error = match store.get(PROVIDER, Some(REPOSITORY)) {
            Ok(_) => panic!("corrupt ciphertext must fail"),
            Err(error) => error,
        };
        let message = error.to_string();
        assert!(!message.contains("corrupt-ciphertext"));
        assert!(!message.contains(KEY));
    }
}
