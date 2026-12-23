use std::path::Path;
use std::sync::Mutex;

use diesel::prelude::*;
use diesel::sqlite::SqliteConnection;
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};

use crate::credentials_schema::git_host_credentials::dsl as credentials;
use crate::errors::CredentialError;
use crate::sqlite_cipher::SqliteCipher;
use ports_outbound::{CredentialStoreError, CredentialStorePort};
use value_objects::{NonEmptyText, RepositoryOperationResult, RepositoryPath};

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
        let provider = NonEmptyText::new(provider_name.to_owned())
            .map_err(|_| CredentialError::InvalidUtf8)?;
        let scope = repository_name
            .filter(|value| !value.trim().is_empty())
            .map(|value| RepositoryPath::new(value.to_owned()))
            .transpose()
            .map_err(|_| CredentialError::InvalidUtf8)?;
        let secret =
            NonEmptyText::new(credential.to_owned()).map_err(|_| CredentialError::InvalidUtf8)?;
        self.store_domain(&provider, scope.as_ref(), &secret)
    }

    fn store_domain(
        &self,
        provider_name: &NonEmptyText,
        repository_name: Option<&RepositoryPath>,
        credential: &NonEmptyText,
    ) -> Result<(), CredentialError> {
        let repository_name = repository_name.map(RepositoryPath::as_str);
        let ciphertext = self.cipher.encrypt(credential.as_str());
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
                                .filter(credentials::provider.eq(provider_name.as_str()))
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
                                    .filter(credentials::provider.eq(provider_name.as_str()))
                                    .filter(credentials::repository.is_null()),
                            )
                            .execute(connection)
                        },
                        Ok,
                    )?;

                diesel::insert_into(credentials::git_host_credentials)
                    .values((
                        credentials::provider.eq(provider_name.as_str().to_owned()),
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
        let provider = NonEmptyText::new(provider_name.to_owned())
            .map_err(|_| CredentialError::InvalidUtf8)?;
        let scope = repository_name
            .filter(|value| !value.trim().is_empty())
            .map(|value| RepositoryPath::new(value.to_owned()))
            .transpose()
            .map_err(|_| CredentialError::InvalidUtf8)?;
        self.get_domain(&provider, scope.as_ref())
    }

    pub fn get_domain(
        &self,
        provider_name: &NonEmptyText,
        repository_name: Option<&RepositoryPath>,
    ) -> Result<Option<String>, CredentialError> {
        let ciphertext = {
            let mut connection = self
                .connection
                .lock()
                .map_err(|_| CredentialError::ConnectionPoisoned)?;
            let exact_ciphertext = repository_name
                .map(RepositoryPath::as_str)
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
        provider_name: &NonEmptyText,
        repository_name: &str,
    ) -> QueryResult<Option<Vec<u8>>> {
        credentials::git_host_credentials
            .filter(credentials::provider.eq(provider_name.as_str()))
            .filter(credentials::repository.eq(Some(repository_name)))
            .select(credentials::ciphertext)
            .first(connection)
            .optional()
    }

    fn find_global(
        connection: &mut SqliteConnection,
        provider_name: &NonEmptyText,
    ) -> QueryResult<Option<Vec<u8>>> {
        credentials::git_host_credentials
            .filter(credentials::provider.eq(provider_name.as_str()))
            .filter(credentials::repository.is_null())
            .select(credentials::ciphertext)
            .first(connection)
            .optional()
    }
}

impl CredentialStorePort for EncryptedCredentialStore {
    fn store_credential(
        &self,
        provider: &NonEmptyText,
        repository: Option<&RepositoryPath>,
        credential: &NonEmptyText,
    ) -> Result<RepositoryOperationResult, CredentialStoreError> {
        EncryptedCredentialStore::store_domain(self, provider, repository, credential)
            .map(|()| RepositoryOperationResult::new(Some(0), String::new(), String::new()))
            .map_err(|error| CredentialStoreError::new(error.to_string()))
    }
}
