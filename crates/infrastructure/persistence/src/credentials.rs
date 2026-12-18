use std::path::Path;
use std::sync::Mutex;

use diesel::prelude::*;
use diesel::sqlite::SqliteConnection;
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};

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
        let repository_name = repository_name.filter(|repository| !repository.is_empty());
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
