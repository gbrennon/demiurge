use std::sync::{Arc, Mutex};

use ports_inbound::{ReviewApplicationError, StoreCredentialPort, StoreCredentialRequest};
use ports_outbound::{CredentialStoreError, CredentialStorePort};
use services::CredentialStoreService;
use value_objects::{NonEmptyText, RepositoryOperationResult, RepositoryPath};

type StoredCredential = (String, Option<String>, String);

struct FakeStore {
    result: Result<RepositoryOperationResult, CredentialStoreError>,
    calls: Arc<Mutex<Vec<StoredCredential>>>,
}

impl CredentialStorePort for FakeStore {
    fn store_credential(
        &self,
        provider: &NonEmptyText,
        repository: Option<&RepositoryPath>,
        credential: &NonEmptyText,
    ) -> Result<RepositoryOperationResult, CredentialStoreError> {
        self.calls.lock().expect("calls lock").push((
            provider.as_str().to_owned(),
            repository.map(|value| value.as_str().to_owned()),
            credential.as_str().to_owned(),
        ));
        self.result.clone()
    }
}

#[test]
fn delegates_and_preserves_verification_result() {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let service = CredentialStoreService::new(Arc::new(FakeStore {
        result: Ok(RepositoryOperationResult::new(
            Some(1),
            String::new(),
            String::new(),
        )),
        calls: Arc::clone(&calls),
    }));

    let response = service
        .execute(StoreCredentialRequest::new(
            "forgejo".to_owned(),
            Some("acme/demo".to_owned()),
            "token".to_owned(),
        ))
        .expect("credential storage succeeds");

    assert!(!response.is_verified());
    assert_eq!(
        calls.lock().expect("calls lock").as_slice(),
        [(
            "forgejo".to_owned(),
            Some("acme/demo".to_owned()),
            "token".to_owned()
        )]
    );
}

#[test]
fn maps_outbound_failure_to_workflow_error() {
    let service = CredentialStoreService::new(Arc::new(FakeStore {
        result: Err(CredentialStoreError::new("database unavailable")),
        calls: Arc::new(Mutex::new(Vec::new())),
    }));

    let error = service
        .execute(StoreCredentialRequest::new(
            "forgejo".to_owned(),
            None,
            "token".to_owned(),
        ))
        .expect_err("credential storage fails");

    assert_eq!(
        error,
        ReviewApplicationError::Workflow("database unavailable".to_owned())
    );
}
