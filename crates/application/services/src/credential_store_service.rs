use std::sync::Arc;

use ports_inbound::{
    ReviewApplicationError, StoreCredentialPort, StoreCredentialRequest, StoreCredentialResponse,
};
use ports_outbound::CredentialStorePort;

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
        self.store
            .store(
                request.provider(),
                request.repository(),
                request.credential(),
            )
            .map(|result| StoreCredentialResponse::new(result.is_verified()))
            .map_err(|error| ReviewApplicationError::Workflow(error.message().to_owned()))
    }
}
