use std::path::Path;

use git_host::GitHostCredentialProvider;
use ports_outbound::GitHostError;
use rusqlite::{Connection, OptionalExtension, params};

use crate::errors::CredentialError;
use crate::sqlite_cipher::SqliteCipher;
const CREATE_CREDENTIALS_TABLE: &str = "\
    CREATE TABLE IF NOT EXISTS git_host_credentials (\
        provider TEXT NOT NULL,\
        repository TEXT,\
        ciphertext BLOB NOT NULL,\
        PRIMARY KEY (provider, repository)\
    )\
";
const CREATE_GLOBAL_CREDENTIAL_INDEX: &str = "\
    CREATE UNIQUE INDEX IF NOT EXISTS idx_git_host_credentials_provider_global_unique \
    ON git_host_credentials(provider) \
    WHERE repository IS NULL OR repository = ''\
";

pub struct EncryptedCredentialStore {
    connection: Connection,
    cipher: SqliteCipher,
}

impl EncryptedCredentialStore {
    pub fn open<P: AsRef<Path>>(path: P, key: &str) -> Result<Self, CredentialError> {
        let cipher = SqliteCipher::new(key)?;
        let connection = Connection::open(path).map_err(CredentialError::Database)?;
        connection
            .execute(CREATE_CREDENTIALS_TABLE, [])
            .map_err(CredentialError::Database)?;
        Self::normalize_global_scopes(&connection)?;

        Ok(Self { connection, cipher })
    }

    fn normalize_global_scopes(connection: &Connection) -> Result<(), CredentialError> {
        let transaction = connection
            .unchecked_transaction()
            .map_err(CredentialError::Database)?;
        transaction
            .execute(
                "DELETE FROM git_host_credentials \
                 WHERE repository IS NULL \
                   AND rowid NOT IN (\
                       SELECT MIN(rowid) \
                       FROM git_host_credentials \
                       WHERE repository IS NULL \
                       GROUP BY provider\
                   )",
                [],
            )
            .map_err(CredentialError::Database)?;
        transaction
            .execute(
                "DELETE FROM git_host_credentials \
                 WHERE repository = '' \
                   AND EXISTS (\
                       SELECT 1 FROM git_host_credentials AS canonical \
                       WHERE canonical.provider = git_host_credentials.provider \
                         AND canonical.repository IS NULL\
                   )",
                [],
            )
            .map_err(CredentialError::Database)?;
        transaction
            .execute(
                "UPDATE git_host_credentials SET repository = NULL WHERE repository = ''",
                [],
            )
            .map_err(CredentialError::Database)?;
        transaction
            .execute(
                "DROP INDEX IF EXISTS idx_git_host_credentials_provider_global_unique",
                [],
            )
            .map_err(CredentialError::Database)?;
        transaction
            .execute(CREATE_GLOBAL_CREDENTIAL_INDEX, [])
            .map_err(CredentialError::Database)?;
        transaction.commit().map_err(CredentialError::Database)
    }

    pub fn get(
        &self,
        provider: &str,
        repository: Option<&str>,
    ) -> Result<Option<String>, CredentialError> {
        let ciphertext = match repository {
            Some(repository) => match self
                .find_exact(provider, repository)
                .map_err(CredentialError::Database)?
            {
                Some(ciphertext) => Some(ciphertext),
                None => self
                    .find_global(provider)
                    .map_err(CredentialError::Database)?,
            },
            None => self
                .find_global(provider)
                .map_err(CredentialError::Database)?,
        };

        ciphertext
            .map(|value| self.cipher.decrypt(&value))
            .transpose()
    }

    fn find_exact(&self, provider: &str, repository: &str) -> rusqlite::Result<Option<Vec<u8>>> {
        self.connection
            .query_row(
                "SELECT ciphertext FROM git_host_credentials \
                 WHERE provider = ?1 AND repository = ?2",
                params![provider, repository],
                |row| row.get(0),
            )
            .optional()
    }

    fn find_global(&self, provider: &str) -> rusqlite::Result<Option<Vec<u8>>> {
        self.connection
            .query_row(
                "SELECT ciphertext FROM git_host_credentials \
                 WHERE provider = ?1 AND repository IS NULL",
                params![provider],
                |row| row.get(0),
            )
            .optional()
    }
}

impl GitHostCredentialProvider for EncryptedCredentialStore {
    fn token_for(&self, repository: &str) -> Result<Option<String>, GitHostError> {
        self.get("forgejo", Some(repository))
            .map_err(|error| GitHostError::Provider(error.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use std::thread;

    use git_host::ForgejoGitHost;
    use ports_outbound::GitHostPort;
    use rusqlite::{Connection, params};
    use tempfile::TempDir;
    use tiny_http::{Response, Server};

    use super::{CREATE_CREDENTIALS_TABLE, EncryptedCredentialStore};
    use crate::sqlite_cipher::SqliteCipher;

    const KEY: &str = "store encryption key";
    const WRONG_KEY: &str = "wrong encryption key";
    const PROVIDER: &str = "forgejo";
    const REPOSITORY: &str = "gbrennon/demiurge";
    const TOKEN: &str = "credential-token";

    fn database_path(directory: &TempDir) -> std::path::PathBuf {
        directory.path().join("credentials.sqlite")
    }

    fn store_with_schema(directory: &TempDir, key: &str) -> EncryptedCredentialStore {
        EncryptedCredentialStore::open(database_path(directory), key).expect("store opens")
    }
    fn create_legacy_database(directory: &TempDir) {
        let connection = Connection::open(database_path(directory)).expect("database opens");
        connection
            .execute(CREATE_CREDENTIALS_TABLE, [])
            .expect("legacy schema creates");
    }

    fn insert_credential(
        directory: &TempDir,
        provider: &str,
        repository: Option<&str>,
        key: &str,
        token: &str,
    ) {
        let connection = Connection::open(database_path(directory)).expect("database opens");
        let ciphertext = SqliteCipher::new(key).expect("valid key").encrypt(token);
        connection
            .execute(
                "INSERT INTO git_host_credentials (provider, repository, ciphertext) VALUES (?1, ?2, ?3)",
                params![provider, repository, ciphertext],
            )
            .expect("credential inserts");
    }

    fn insert_corrupt_credential(directory: &TempDir) {
        let connection = Connection::open(database_path(directory)).expect("database opens");
        connection
            .execute(
                "INSERT INTO git_host_credentials (provider, repository, ciphertext) VALUES (?1, ?2, ?3)",
                params![PROVIDER, REPOSITORY, b"corrupt-ciphertext"],
            )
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
                    r#"{"number":7,"title":"Improve review","body":"Details","html_url":"https://forgejo.example/acme/demo/pulls/7","head":{"sha":"abc123"}}"#,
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
    fn rejects_duplicate_provider_global_credentials() {
        let directory = TempDir::new().expect("temporary directory");
        let _store = store_with_schema(&directory, KEY);
        insert_credential(&directory, PROVIDER, None, KEY, TOKEN);

        let connection = Connection::open(database_path(&directory)).expect("database opens");
        let ciphertext = SqliteCipher::new(KEY)
            .expect("valid key")
            .encrypt("second-token");
        let error = connection
            .execute(
                "INSERT INTO git_host_credentials (provider, repository, ciphertext) VALUES (?1, ?2, ?3)",
                params![PROVIDER, None::<&str>, ciphertext],
            )
            .expect_err("duplicate provider-global credentials must be rejected");

        assert!(matches!(
            error,
            rusqlite::Error::SqliteFailure(error, _)
                if error.code == rusqlite::ErrorCode::ConstraintViolation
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
        insert_credential(&directory, PROVIDER, Some(""), KEY, TOKEN);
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
        insert_credential(&directory, PROVIDER, Some(""), KEY, "legacy-empty-token");
        insert_credential(&directory, PROVIDER, None, KEY, "canonical-null-token");
        let store = store_with_schema(&directory, KEY);

        assert_eq!(
            store
                .get(PROVIDER, Some(REPOSITORY))
                .expect("credential reads"),
            Some("canonical-null-token".to_owned())
        );

        let connection = Connection::open(database_path(&directory)).expect("database opens");
        let (count, repository) = connection
            .query_row(
                "SELECT COUNT(*), MIN(repository) FROM git_host_credentials WHERE provider = ?1",
                params![PROVIDER],
                |row| Ok((row.get::<_, i64>(0)?, row.get::<_, Option<String>>(1)?)),
            )
            .expect("global credentials query");
        assert_eq!(count, 1);
        assert_eq!(repository, None);
        let ciphertext = SqliteCipher::new(KEY)
            .expect("valid key")
            .encrypt("replacement-token");
        let error = connection
            .execute(
                "INSERT INTO git_host_credentials (provider, repository, ciphertext) VALUES (?1, ?2, ?3)",
                params![PROVIDER, Some(""), ciphertext],
            )
            .expect_err("mixed global encodings must be rejected");
        assert!(matches!(
            error,
            rusqlite::Error::SqliteFailure(error, _)
                if error.code == rusqlite::ErrorCode::ConstraintViolation
        ));
    }
    #[test]
    fn normalizes_duplicate_null_global_credentials_before_index_creation() {
        let directory = TempDir::new().expect("temporary directory");
        create_legacy_database(&directory);
        insert_credential(&directory, PROVIDER, None, KEY, "first-null-token");
        insert_credential(&directory, PROVIDER, None, KEY, "second-null-token");

        let store = store_with_schema(&directory, KEY);

        assert_eq!(
            store
                .get(PROVIDER, Some(REPOSITORY))
                .expect("credential reads"),
            Some("first-null-token".to_owned())
        );

        let connection = Connection::open(database_path(&directory)).expect("database opens");
        let count = connection
            .query_row(
                "SELECT COUNT(*) FROM git_host_credentials \
                 WHERE provider = ?1 AND repository IS NULL",
                params![PROVIDER],
                |row| row.get::<_, i64>(0),
            )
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
