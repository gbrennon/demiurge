use std::path::Path;
use std::sync::Mutex;

use diesel::prelude::*;
use diesel::sqlite::SqliteConnection;
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};
use git_host::GitHostCredentialProvider;
use ports_outbound::PullRequestError;

use crate::credentials_schema::git_host_credentials::dsl as credentials;
use crate::errors::CredentialError;
use crate::sqlite_cipher::SqliteCipher;

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("./migrations");

pub struct EncryptedCredentialStore {
    connection: Mutex<SqliteConnection>,
    cipher: SqliteCipher,
}

impl EncryptedCredentialStore {
    pub fn open<P: AsRef<Path>>(path: P, key: &str) -> Result<Self, CredentialError> {
        let cipher = SqliteCipher::new(key)?;
        let database_path = path
            .as_ref()
            .to_str()
            .ok_or(CredentialError::InvalidDatabasePath)?;
        let mut connection =
            SqliteConnection::establish(database_path).map_err(CredentialError::Connection)?;
        connection
            .run_pending_migrations(MIGRATIONS)
            .map_err(CredentialError::Migration)?;

        Ok(Self {
            connection: Mutex::new(connection),
            cipher,
        })
    }

    pub fn store(
        &self,
        provider_name: &str,
        repository_name: Option<&str>,
        credential: &str,
    ) -> Result<(), CredentialError> {
        let ciphertext = self.cipher.encrypt(credential);
        let mut connection = self
            .connection
            .lock()
            .map_err(|_| CredentialError::ConnectionPoisoned)?;

        connection
            .transaction(|connection| {
                let base_query = credentials::git_host_credentials
                    .filter(credentials::provider.eq(provider_name));
                match repository_name {
                    Some(repository_name) => diesel::delete(
                        base_query
                            .filter(credentials::repository.eq(Some(repository_name.to_owned()))),
                    )
                    .execute(connection)?,
                    None => diesel::delete(base_query.filter(credentials::repository.is_null()))
                        .execute(connection)?,
                };

                diesel::insert_into(credentials::git_host_credentials)
                    .values((
                        credentials::provider.eq(provider_name.to_owned()),
                        credentials::repository.eq(repository_name.map(str::to_owned)),
                        credentials::ciphertext.eq(ciphertext.clone()),
                    ))
                    .execute(connection)?;
                Ok(())
            })
            .map_err(CredentialError::Database)
    }

    pub fn get(
        &self,
        provider_name: &str,
        repository_name: Option<&str>,
    ) -> Result<Option<String>, CredentialError> {
        let ciphertext = {
            let mut connection = self
                .connection
                .lock()
                .map_err(|_| CredentialError::ConnectionPoisoned)?;
            match repository_name {
                Some(repository_name) => {
                    match Self::find_exact(&mut connection, provider_name, repository_name)
                        .map_err(CredentialError::Database)?
                    {
                        Some(ciphertext) => Some(ciphertext),
                        None => Self::find_global(&mut connection, provider_name)
                            .map_err(CredentialError::Database)?,
                    }
                }
                None => Self::find_global(&mut connection, provider_name)
                    .map_err(CredentialError::Database)?,
            }
        };

        ciphertext
            .map(|value| self.cipher.decrypt(&value))
            .transpose()
    }

    fn find_exact(
        connection: &mut SqliteConnection,
        provider_name: &str,
        repository_name: &str,
    ) -> QueryResult<Option<Vec<u8>>> {
        credentials::git_host_credentials
            .filter(credentials::provider.eq(provider_name))
            .filter(credentials::repository.eq(Some(repository_name)))
            .select(credentials::ciphertext)
            .first(connection)
            .optional()
    }

    fn find_global(
        connection: &mut SqliteConnection,
        provider_name: &str,
    ) -> QueryResult<Option<Vec<u8>>> {
        credentials::git_host_credentials
            .filter(credentials::provider.eq(provider_name))
            .filter(credentials::repository.is_null())
            .select(credentials::ciphertext)
            .first(connection)
            .optional()
    }
}

impl GitHostCredentialProvider for EncryptedCredentialStore {
    fn token_for(&self, repository: &str) -> Result<Option<String>, PullRequestError> {
        self.get("forgejo", Some(repository))
            .map_err(|error| PullRequestError::Provider(error.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use std::thread;

    use diesel::connection::SimpleConnection;
    use diesel::prelude::*;
    use diesel::sqlite::SqliteConnection;
    use diesel_migrations::MigrationHarness;
    use git_host::ForgejoGitHost;
    use ports_outbound::PullRequestPort;
    use tempfile::TempDir;
    use tiny_http::{Response, Server};

    use super::{EncryptedCredentialStore, MIGRATIONS};
    use crate::credentials_schema::git_host_credentials::dsl as credentials;
    use crate::sqlite_cipher::SqliteCipher;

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
    fn sends_stored_credential_as_forgejo_authorization_header() {
        let directory = TempDir::new().expect("temporary directory");
        let store = store_with_schema(&directory, KEY);
        insert_credential(&directory, PROVIDER, None, KEY, TOKEN);

        let server = Server::http("127.0.0.1:0").expect("bind test server");
        let endpoint = format!("http://{}", server.server_addr());
        let server_thread = thread::spawn(move || {
            let request = server.recv().expect("accept test request");
            let authorization = request
                .headers()
                .iter()
                .find(|header| header.field.equiv("Authorization"))
                .map(|header| header.value.as_str().to_owned());
            request
                .respond(Response::from_string(
                    r#"{"number":7,"title":"Improve review","head":{"sha":"abc123","ref":"feature/reviews"},"base":{"ref":"main"}}"#,
                ))
                .expect("write test response");
            authorization
        });
        let adapter = ForgejoGitHost::new(endpoint, Box::new(store));

        adapter
            .fetch_pull_request(
                &value_objects::NonEmptyText::new("acme").expect("valid owner"),
                &value_objects::NonEmptyText::new("demo").expect("valid repository"),
                &value_objects::PullRequestId::new("7").expect("valid pull request"),
            )
            .expect("pull request should parse");

        assert_eq!(
            server_thread
                .join()
                .expect("test server should finish")
                .as_deref(),
            Some("token credential-token")
        );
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
