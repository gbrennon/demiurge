use std::sync::{Arc, Mutex};

use ports_inbound::{ReviewApplicationError, StoreCredentialPort, StoreCredentialRequest};
use ports_outbound::{CredentialStoreError, CredentialStorePort};
use services::CredentialStoreService;
use value_objects::{CredentialStoreResult, NonEmptyText, RepositoryPath};

type StoredCredential = (String, Option<String>, String);

struct FakeStore {
    result: Result<CredentialStoreResult, CredentialStoreError>,
    calls: Arc<Mutex<Vec<StoredCredential>>>,
}

impl CredentialStorePort for FakeStore {
    fn store_credential(
        &self,
        provider: &NonEmptyText,
        repository: Option<&RepositoryPath>,
        credential: &NonEmptyText,
    ) -> Result<CredentialStoreResult, CredentialStoreError> {
        self.calls.lock().expect("calls lock").push((
            provider.as_str().to_owned(),
            repository.map(|value| value.as_str().to_owned()),
            credential.as_str().to_owned(),
        ));
        self.result.clone()
    }

    fn get_credential(
        &self,
        _provider: &NonEmptyText,
        _repository: Option<&RepositoryPath>,
    ) -> Result<Option<NonEmptyText>, CredentialStoreError> {
        Ok(None)
    }
}

#[test]
fn delegates_and_preserves_negative_verification_result() {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let service = CredentialStoreService::new(Arc::new(FakeStore {
        result: Ok(CredentialStoreResult::new(false)),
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
fn delegates_and_preserves_positive_verification_result() {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let service = CredentialStoreService::new(Arc::new(FakeStore {
        result: Ok(CredentialStoreResult::new(true)),
        calls: Arc::clone(&calls),
    }));

    let response = service
        .execute(StoreCredentialRequest::new(
            "forgejo".to_owned(),
            Some("acme/demo".to_owned()),
            "token".to_owned(),
        ))
        .expect("credential storage succeeds");

    assert!(response.is_verified());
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
        result: Err(CredentialStoreError::Unavailable(
            "database unavailable".to_owned(),
        )),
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

#[test]
fn whitespace_repository_is_normalized_to_global_scope() {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let service = CredentialStoreService::new(Arc::new(FakeStore {
        result: Ok(CredentialStoreResult::new(true)),
        calls: Arc::clone(&calls),
    }));

    service
        .execute(StoreCredentialRequest::new(
            "forgejo".to_owned(),
            Some("   ".to_owned()),
            "token".to_owned(),
        ))
        .expect("whitespace repository is accepted as global scope");

    assert_eq!(
        calls.lock().expect("calls lock").as_slice(),
        [("forgejo".to_owned(), None, "token".to_owned())]
    );
}

#[test]
fn repeated_store_requests_are_forwarded_independently() {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let service = CredentialStoreService::new(Arc::new(FakeStore {
        result: Ok(CredentialStoreResult::new(true)),
        calls: Arc::clone(&calls),
    }));

    for token in ["first", "replacement"] {
        service
            .execute(StoreCredentialRequest::new(
                "forgejo".to_owned(),
                Some("acme/demo".to_owned()),
                token.to_owned(),
            ))
            .expect("repeated credential storage succeeds");
    }

    assert_eq!(
        calls.lock().expect("calls lock").as_slice(),
        [
            (
                "forgejo".to_owned(),
                Some("acme/demo".to_owned()),
                "first".to_owned()
            ),
            (
                "forgejo".to_owned(),
                Some("acme/demo".to_owned()),
                "replacement".to_owned()
            ),
        ]
    );
}
