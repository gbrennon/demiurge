use std::path::Path;
use std::sync::{Arc, Mutex};

use diesel::prelude::*;
use diesel::sqlite::SqliteConnection;
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};

use crate::credentials_schema::git_host_credentials::dsl as credentials;
use crate::errors::CredentialError;
use crate::sqlite_cipher::SqliteCipher;
use ports_outbound::{CredentialStoreError, CredentialStorePort};
use value_objects::{CredentialStoreResult, NonEmptyText, RepositoryPath};

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("./migrations");

pub struct EncryptedCredentialStore {
    connection: Mutex<SqliteConnection>,
    cipher: SqliteCipher,
}

impl EncryptedCredentialStore {
    /// Opens the encrypted SQLite store and applies all pending migrations.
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

    /// Stores a credential, treating an empty repository scope as global.
    ///
    /// Callers should provide non-empty provider and credential values.
    pub fn store(
        &self,
        provider_name: &str,
        repository_name: Option<&str>,
        credential: &str,
    ) -> Result<(), CredentialError> {
        let repository_name = repository_name.filter(|repository| !repository.is_empty());
        let ciphertext = self.cipher.encrypt(credential);
        let mut connection = self
            .connection
            .lock()
            .map_err(|_| CredentialError::ConnectionPoisoned)?;

        connection
            .transaction(|connection| {
                repository_name
                    .map(|repository_name| {
                        diesel::delete(
                            credentials::git_host_credentials
                                .filter(credentials::provider.eq(provider_name))
                                .filter(
                                    credentials::repository.eq(Some(repository_name.to_owned())),
                                ),
                        )
                        .execute(connection)
                    })
                    .transpose()?
                    .map_or_else(
                        || {
                            diesel::delete(
                                credentials::git_host_credentials
                                    .filter(credentials::provider.eq(provider_name))
                                    .filter(credentials::repository.is_null()),
                            )
                            .execute(connection)
                        },
                        Ok,
                    )?;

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

    /// Reads the repository-scoped credential, falling back to the global value.
    ///
    /// Returns `None` when no credential exists for either scope.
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
            let exact_ciphertext = repository_name
                .map(|repository_name| {
                    Self::find_exact(&mut connection, provider_name, repository_name)
                })
                .transpose()
                .map_err(CredentialError::Database)?
                .flatten();
            exact_ciphertext
                .map_or_else(
                    || Self::find_global(&mut connection, provider_name),
                    |ciphertext| Ok(Some(ciphertext)),
                )
                .map_err(CredentialError::Database)?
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

pub struct CredentialStorePortAdapter {
    store: Arc<EncryptedCredentialStore>,
}

impl CredentialStorePortAdapter {
    /// Creates the domain-typed outbound adapter over an encrypted credential store.
    pub fn new(store: Arc<EncryptedCredentialStore>) -> Self {
        Self { store }
    }
}

// Keep storage failures actionable at the port boundary: invalid key/ciphertext
// data is distinct from unavailable infrastructure, while constraint conflicts
// remain distinguishable from both.
fn is_constraint_violation(kind: diesel::result::DatabaseErrorKind) -> bool {
    matches!(
        kind,
        diesel::result::DatabaseErrorKind::UniqueViolation
            | diesel::result::DatabaseErrorKind::ForeignKeyViolation
            | diesel::result::DatabaseErrorKind::RestrictViolation
            | diesel::result::DatabaseErrorKind::NotNullViolation
            | diesel::result::DatabaseErrorKind::CheckViolation
            | diesel::result::DatabaseErrorKind::ExclusionViolation
    )
}

fn map_credential_error(error: CredentialError) -> CredentialStoreError {
    let message = error.to_string();

    match error {
        CredentialError::InvalidKey
        | CredentialError::DecryptionFailed
        | CredentialError::InvalidUtf8
        | CredentialError::InvalidDatabasePath => CredentialStoreError::Invalid(message),
        CredentialError::Database(diesel::result::Error::DatabaseError(kind, _))
            if is_constraint_violation(kind) =>
        {
            CredentialStoreError::Conflict(message)
        }
        // Non-constraint database failures indicate unavailable infrastructure.
        CredentialError::Connection(_)
        | CredentialError::Database(_)
        | CredentialError::Migration(_)
        | CredentialError::ConnectionPoisoned => CredentialStoreError::Unavailable(message),
    }
}

impl CredentialStorePort for CredentialStorePortAdapter {
    fn store_credential(
        &self,
        provider: &NonEmptyText,
        repository: Option<&RepositoryPath>,
        credential: &NonEmptyText,
    ) -> Result<CredentialStoreResult, CredentialStoreError> {
        self.store
            .store(
                provider.as_str(),
                repository.map(RepositoryPath::as_str),
                credential.as_str(),
            )
            // A committed encrypted write is the verified success state exposed by this port.
            .map(|()| CredentialStoreResult::new(true))
            .map_err(map_credential_error)
    }

    fn get_credential(
        &self,
        provider: &NonEmptyText,
        repository: Option<&RepositoryPath>,
    ) -> Result<Option<NonEmptyText>, CredentialStoreError> {
        self.store
            .get(provider.as_str(), repository.map(RepositoryPath::as_str))
            .map_err(map_credential_error)?
            .map(|credential| {
                NonEmptyText::new(credential).map_err(|_| {
                    CredentialStoreError::Invalid("stored credential must not be empty".to_owned())
                })
            })
            .transpose()
    }
}

#[cfg(test)]
mod tests {
    use diesel::result::{DatabaseErrorKind, Error as DieselError};

    use super::{is_constraint_violation, map_credential_error};
    use crate::errors::CredentialError;
    use ports_outbound::CredentialStoreError;

    #[test]
    fn classifies_database_constraint_kinds_as_conflicts() {
        assert!(is_constraint_violation(DatabaseErrorKind::UniqueViolation));
        assert!(is_constraint_violation(
            DatabaseErrorKind::ForeignKeyViolation
        ));
        assert!(is_constraint_violation(DatabaseErrorKind::CheckViolation));
        assert!(!is_constraint_violation(
            DatabaseErrorKind::SerializationFailure
        ));
    }

    #[test]
    fn maps_credential_errors_to_port_categories() {
        assert!(matches!(
            map_credential_error(CredentialError::InvalidKey),
            CredentialStoreError::Invalid(_)
        ));
        assert!(matches!(
            map_credential_error(CredentialError::DecryptionFailed),
            CredentialStoreError::Invalid(_)
        ));
        assert!(matches!(
            map_credential_error(CredentialError::InvalidUtf8),
            CredentialStoreError::Invalid(_)
        ));
        assert!(matches!(
            map_credential_error(CredentialError::InvalidDatabasePath),
            CredentialStoreError::Invalid(_)
        ));
        assert!(matches!(
            map_credential_error(CredentialError::Connection(
                diesel::ConnectionError::BadConnection("offline".to_owned())
            )),
            CredentialStoreError::Unavailable(_)
        ));
        assert!(matches!(
            map_credential_error(CredentialError::Migration(Box::new(std::io::Error::other(
                "migration"
            )))),
            CredentialStoreError::Unavailable(_)
        ));
        assert!(matches!(
            map_credential_error(CredentialError::Database(DieselError::NotFound)),
            CredentialStoreError::Unavailable(_)
        ));
        assert!(matches!(
            map_credential_error(CredentialError::Database(DieselError::DatabaseError(
                DatabaseErrorKind::UniqueViolation,
                Box::new(String::from("unique constraint")),
            ))),
            CredentialStoreError::Conflict(_)
        ));
        assert!(matches!(
            map_credential_error(CredentialError::ConnectionPoisoned),
            CredentialStoreError::Unavailable(_)
        ));
    }
}
