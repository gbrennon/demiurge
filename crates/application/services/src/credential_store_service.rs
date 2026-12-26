use std::sync::Arc;

use ports_inbound::{
    ReviewApplicationError, StoreCredentialPort, StoreCredentialRequest, StoreCredentialResponse,
};
use ports_outbound::CredentialStorePort;
use value_objects::{NonEmptyText, RepositoryPath};

pub struct CredentialStoreService {
    store: Arc<dyn CredentialStorePort>,
}

impl CredentialStoreService {
    pub fn new(store: Arc<dyn CredentialStorePort>) -> Self {
        Self { store }
    }
}

impl StoreCredentialPort for CredentialStoreService {
    fn execute(
        &self,
        request: StoreCredentialRequest,
    ) -> Result<StoreCredentialResponse, ReviewApplicationError> {
        let provider = NonEmptyText::new(request.provider().to_owned()).map_err(|_| {
            ReviewApplicationError::Workflow("invalid credential provider".to_owned())
        })?;
        let repository = request
            .repository()
            .filter(|value| !value.trim().is_empty())
            .map(|value| RepositoryPath::new(value.to_owned()))
            .transpose()
            .map_err(|_| {
                ReviewApplicationError::Workflow("invalid credential repository scope".to_owned())
            })?;
        let credential = NonEmptyText::new(request.credential().to_owned()).map_err(|_| {
            ReviewApplicationError::Workflow("invalid credential secret".to_owned())
        })?;

        self.store
            .store_credential(&provider, repository.as_ref(), &credential)
            .map(|result| StoreCredentialResponse::new(result.exit_code() == Some(0)))
            .map_err(|error| ReviewApplicationError::Workflow(error.message().to_owned()))
    }
}
