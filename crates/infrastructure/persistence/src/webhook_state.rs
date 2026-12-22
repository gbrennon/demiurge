use std::path::Path;
use std::sync::Mutex;

use diesel::prelude::*;
use diesel::sqlite::SqliteConnection;
use diesel_migrations::MigrationHarness;
use ports_outbound::WebhookStatePort;
use value_objects::{
    NonEmptyText, RepositoryPath, WebhookDeliveryClaim, WebhookRepositoryStatus,
    WebhookStateMutation,
};

use crate::credentials::MIGRATIONS;
use crate::credentials_schema::{
    daemon_repositories::dsl as repositories, daemon_webhook_deliveries::dsl as deliveries,
};
use crate::errors::WebhookStateError;

pub struct SqliteWebhookStateStore {
    connection: Mutex<SqliteConnection>,
}

impl SqliteWebhookStateStore {
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, WebhookStateError> {
        let database_path = path
            .as_ref()
            .to_str()
            .ok_or(WebhookStateError::InvalidDatabasePath)?;
        let mut connection =
            SqliteConnection::establish(database_path).map_err(WebhookStateError::Connection)?;
        connection
            .run_pending_migrations(MIGRATIONS)
            .map_err(WebhookStateError::Migration)?;

        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    fn lock_connection(
        &self,
    ) -> Result<std::sync::MutexGuard<'_, SqliteConnection>, WebhookStateError> {
        self.connection
            .lock()
            .map_err(|_| WebhookStateError::ConnectionPoisoned)
    }

    fn port_error(error: WebhookStateError) -> ports_outbound::WebhookStateError {
        ports_outbound::WebhookStateError::new(error.to_string())
    }

    fn remove_unconfigured_repositories(
        connection: &mut SqliteConnection,
        configured: &[&str],
    ) -> QueryResult<()> {
        let existing = repositories::daemon_repositories
            .select(repositories::repository)
            .load::<String>(connection)?;
        for repository_name in existing {
            if !configured.contains(&repository_name.as_str()) {
                diesel::delete(
                    repositories::daemon_repositories
                        .filter(repositories::repository.eq(repository_name)),
                )
                .execute(connection)?;
            }
        }
        Ok(())
    }

    fn insert_configured_repositories(
        connection: &mut SqliteConnection,
        configured: &[&str],
    ) -> QueryResult<()> {
        for repository_name in configured {
            diesel::insert_into(repositories::daemon_repositories)
                .values(repositories::repository.eq(*repository_name))
                .on_conflict_do_nothing()
                .execute(connection)?;
        }
        Ok(())
    }

    fn insert_delivery(
        connection: &mut SqliteConnection,
        delivery_id: &str,
        repository_name: &str,
        action_name: &str,
    ) -> QueryResult<WebhookDeliveryClaim> {
        diesel::insert_into(deliveries::daemon_webhook_deliveries)
            .values((
                deliveries::delivery_id.eq(delivery_id),
                deliveries::repository.eq(repository_name),
                deliveries::action.eq(action_name),
                deliveries::status.eq("processing"),
                deliveries::error.eq::<Option<&str>>(None),
            ))
            .execute(connection)?;
        Ok(WebhookDeliveryClaim::Accepted)
    }

    fn retry_delivery(
        connection: &mut SqliteConnection,
        delivery_id: &str,
    ) -> QueryResult<WebhookDeliveryClaim> {
        diesel::update(
            deliveries::daemon_webhook_deliveries.filter(deliveries::delivery_id.eq(delivery_id)),
        )
        .set((
            deliveries::status.eq("processing"),
            deliveries::error.eq::<Option<&str>>(None),
        ))
        .execute(connection)?;
        Ok(WebhookDeliveryClaim::Accepted)
    }

    fn claim_existing_delivery(
        connection: &mut SqliteConnection,
        status: &str,
        delivery_id: &str,
    ) -> QueryResult<WebhookDeliveryClaim> {
        match status {
            "failed" => Self::retry_delivery(connection, delivery_id),
            "processing" | "completed" => Ok(WebhookDeliveryClaim::AlreadyCompleted),
            other => Err(diesel::result::Error::QueryBuilderError(
                format!("unknown webhook delivery status: {other}").into(),
            )),
        }
    }
}

impl WebhookStatePort for SqliteWebhookStateStore {
    fn synchronize_repositories(
        &self,
        configured: Vec<RepositoryPath>,
    ) -> Result<WebhookStateMutation, ports_outbound::WebhookStateError> {
        let configured = configured
            .iter()
            .map(RepositoryPath::as_str)
            .collect::<Vec<_>>();
        let mut connection = self.lock_connection().map_err(Self::port_error)?;
        connection
            .transaction(|connection| {
                Self::remove_unconfigured_repositories(connection, &configured)?;
                Self::insert_configured_repositories(connection, &configured)
            })
            .map(|()| WebhookStateMutation::new())
            .map_err(|error| Self::port_error(WebhookStateError::Database(error)))
    }

    fn is_configured(
        &self,
        repository: &RepositoryPath,
    ) -> Result<WebhookRepositoryStatus, ports_outbound::WebhookStateError> {
        let mut connection = self.lock_connection().map_err(Self::port_error)?;
        repositories::daemon_repositories
            .filter(repositories::repository.eq(repository.as_str()))
            .select(repositories::repository)
            .first::<String>(&mut *connection)
            .optional()
            .map(|value| match value {
                Some(_) => WebhookRepositoryStatus::Configured,
                None => WebhookRepositoryStatus::Unconfigured,
            })
            .map_err(|error| Self::port_error(WebhookStateError::Database(error)))
    }

    fn begin_delivery(
        &self,
        delivery_id: &NonEmptyText,
        repository: &RepositoryPath,
        action: &NonEmptyText,
    ) -> Result<WebhookDeliveryClaim, ports_outbound::WebhookStateError> {
        let mut connection = self.lock_connection().map_err(Self::port_error)?;
        connection
            .transaction(|connection| {
                let status = deliveries::daemon_webhook_deliveries
                    .filter(deliveries::delivery_id.eq(delivery_id.as_str()))
                    .select(deliveries::status)
                    .first::<String>(connection)
                    .optional()?;
                match status.as_deref() {
                    None => Self::insert_delivery(
                        connection,
                        delivery_id.as_str(),
                        repository.as_str(),
                        action.as_str(),
                    ),
                    Some(status) => Self::claim_existing_delivery(
                        connection,
                        status,
                        delivery_id.as_str(),
                    ),
                }
            })
            .map_err(|error| Self::port_error(WebhookStateError::Database(error)))
    }

    fn complete_delivery(
        &self,
        delivery_id: &NonEmptyText,
    ) -> Result<WebhookStateMutation, ports_outbound::WebhookStateError> {
        let mut connection = self.lock_connection().map_err(Self::port_error)?;
        let updated = diesel::update(
            deliveries::daemon_webhook_deliveries.filter(deliveries::delivery_id.eq(delivery_id.as_str())),
        )
        .set((
            deliveries::status.eq("completed"),
            deliveries::error.eq::<Option<&str>>(None),
        ))
        .execute(&mut *connection)
        .map_err(|error| Self::port_error(WebhookStateError::Database(error)))?;
        if updated == 1 {
            Ok(WebhookStateMutation::new())
        } else {
            Err(Self::port_error(WebhookStateError::RepositoryState(
                format!("delivery '{}' does not exist", delivery_id.as_str()),
            )))
        }
    }

    fn fail_delivery(
        &self,
        delivery_id: &NonEmptyText,
        error: &NonEmptyText,
    ) -> Result<WebhookStateMutation, ports_outbound::WebhookStateError> {
        let mut connection = self.lock_connection().map_err(Self::port_error)?;
        let updated = diesel::update(
            deliveries::daemon_webhook_deliveries.filter(deliveries::delivery_id.eq(delivery_id.as_str())),
        )
        .set((
            deliveries::status.eq("failed"),
            deliveries::error.eq(error.as_str()),
        ))
        .execute(&mut *connection)
        .map_err(|database_error| Self::port_error(WebhookStateError::Database(database_error)))?;
        if updated == 1 {
            Ok(WebhookStateMutation::new())
        } else {
            Err(Self::port_error(WebhookStateError::RepositoryState(
                format!("delivery '{}' does not exist", delivery_id.as_str()),
            )))
        }
    }
}
