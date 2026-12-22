mod tests {
    use std::cell::RefCell;

    use ports_inbound::{
        ReviewApplicationError, StoreCredentialPort, StoreCredentialRequest,
        StoreCredentialResponse, execute_store_credential,
    };

    struct FakeStoreCredentialPort {
        received: RefCell<Option<StoreCredentialRequest>>,
        response: StoreCredentialResponse,
    }

    impl FakeStoreCredentialPort {
        fn new(response: StoreCredentialResponse) -> Self {
            Self {
                received: RefCell::new(None),
                response,
            }
        }
    }

    impl StoreCredentialPort for FakeStoreCredentialPort {
        fn execute(
            &self,
            request: StoreCredentialRequest,
        ) -> Result<StoreCredentialResponse, ReviewApplicationError> {
            self.received.replace(Some(request));
            Ok(self.response.clone())
        }
    }

    #[test]
    fn preserves_global_credential_scope_and_verification() {
        let port = FakeStoreCredentialPort::new(StoreCredentialResponse::new(true));

        let response = execute_store_credential(
            &port,
            "forgejo".to_owned(),
            None,
            "secret".to_owned(),
        )
        .expect("credential request succeeds");

        let request = port.received.borrow();
        let request = request.as_ref().expect("port receives request");
        assert_eq!(request.provider(), "forgejo");
        assert_eq!(request.repository(), None);
        assert_eq!(request.credential(), "secret");
        assert!(response.is_verified());
    }

    #[test]
    fn preserves_repository_credential_scope() {
        let port = FakeStoreCredentialPort::new(StoreCredentialResponse::new(false));

        let response = execute_store_credential(
            &port,
            "forgejo".to_owned(),
            Some("acme/demo".to_owned()),
            "secret".to_owned(),
        )
        .expect("credential request succeeds");

        let request = port.received.borrow();
        let request = request.as_ref().expect("port receives request");
        assert_eq!(request.repository(), Some("acme/demo"));
        assert!(!response.is_verified());
    }
}
