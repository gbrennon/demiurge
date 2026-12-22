mod tests {
    use clap::Parser;
    use cli::Cli;
    use ports_inbound::{
        ReviewApplicationError, StoreCredentialPort, StoreCredentialRequest,
        StoreCredentialResponse,
    };
    use std::cell::RefCell;

    struct RecordingStoreCredentialPort {
        response: StoreCredentialResponse,
        request: RefCell<Option<StoreCredentialRequest>>,
    }

    impl RecordingStoreCredentialPort {
        fn returning(response: StoreCredentialResponse) -> Self {
            Self {
                response,
                request: RefCell::new(None),
            }
        }
    }

    impl StoreCredentialPort for RecordingStoreCredentialPort {
        fn execute(
            &self,
            request: StoreCredentialRequest,
        ) -> Result<StoreCredentialResponse, ReviewApplicationError> {
            self.request.replace(Some(request));
            Ok(self.response.clone())
        }
    }

    #[test]
    fn parses_store_credential_arguments() {
        let cli = Cli::try_parse_from([
            "demiurge",
            "store-credential",
            "--provider",
            "forgejo",
            "--repository",
            "acme/demo",
            "--credential",
            "secret",
        ])
        .expect("valid credential arguments");

        let credential = cli.store_credential();
        assert_eq!(credential.provider(), "forgejo");
        assert_eq!(credential.repository(), Some("acme/demo"));
        assert_eq!(credential.credential(), "secret");
    }

    #[test]
    fn executes_store_credential_through_injected_port() {
        let port = RecordingStoreCredentialPort::returning(StoreCredentialResponse::new(true));

        let output = Cli::run_store_credential(
            [
                "demiurge".to_owned(),
                "store-credential".to_owned(),
                "--provider".to_owned(),
                "forgejo".to_owned(),
                "--credential".to_owned(),
                "secret".to_owned(),
            ],
            &port,
        )
        .expect("credential storage should succeed");

        let request = port.request.borrow();
        let request = request.as_ref().expect("port receives request");
        assert_eq!(request.provider(), "forgejo");
        assert_eq!(request.repository(), None);
        assert_eq!(request.credential(), "secret");
        assert_eq!(output, "true\n");
    }

    #[test]
    fn prints_false_when_credential_verification_fails() {
        let port = RecordingStoreCredentialPort::returning(StoreCredentialResponse::new(false));

        let output = Cli::run_store_credential(
            [
                "demiurge".to_owned(),
                "store-credential".to_owned(),
                "--provider".to_owned(),
                "forgejo".to_owned(),
                "--credential".to_owned(),
                "secret".to_owned(),
            ],
            &port,
        )
        .expect("credential storage should succeed");

        assert_eq!(output, "false\n");
    }
}
