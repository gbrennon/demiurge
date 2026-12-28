mod tests {
    use std::env;
    use std::ffi::OsString;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::{Mutex, OnceLock};

    use container::{Container, ContainerError, CredentialError};
    use persistence::SqliteWebhookStateStore;
    use ports_inbound::execute_store_credential;
    use ports_outbound::WebhookStatePort;
    use tempfile::TempDir;
    use value_objects::{RepositoryPath, WebhookRepositoryStatus};

    fn environment_lock() -> &'static Mutex<()> {
        static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
        LOCK.get_or_init(|| Mutex::new(()))
    }

    struct EnvironmentGuard {
        xdg_config_home: Option<OsString>,
        home: Option<OsString>,
        encryption_key: Option<OsString>,
        webhook_secret: Option<OsString>,
    }

    impl EnvironmentGuard {
        fn set(xdg_config_home: Option<&Path>, home: &Path, encryption_key: Option<&str>) -> Self {
            let guard = Self {
                xdg_config_home: env::var_os("XDG_CONFIG_HOME"),
                home: env::var_os("HOME"),
                encryption_key: env::var_os("DEMIURGE_ENCRYPTION_KEY"),
                webhook_secret: env::var_os("DEMIURGE_WEBHOOK_SECRET"),
            };

            unsafe {
                xdg_config_home.map_or_else(
                    || env::remove_var("XDG_CONFIG_HOME"),
                    |path| env::set_var("XDG_CONFIG_HOME", path),
                );
                env::set_var("HOME", home);
                encryption_key.map_or_else(
                    || env::remove_var("DEMIURGE_ENCRYPTION_KEY"),
                    |key| env::set_var("DEMIURGE_ENCRYPTION_KEY", key),
                );
            }

            guard
        }
    }

    impl EnvironmentGuard {
        fn with_webhook_secret(self, secret: Option<&str>) -> Self {
            unsafe {
                secret.map_or_else(
                    || env::remove_var("DEMIURGE_WEBHOOK_SECRET"),
                    |value| env::set_var("DEMIURGE_WEBHOOK_SECRET", value),
                );
            }
            self
        }
    }

    impl Drop for EnvironmentGuard {
        fn drop(&mut self) {
            restore_environment("XDG_CONFIG_HOME", self.xdg_config_home.take());
            restore_environment("HOME", self.home.take());
            restore_environment("DEMIURGE_ENCRYPTION_KEY", self.encryption_key.take());
            restore_environment("DEMIURGE_WEBHOOK_SECRET", self.webhook_secret.take());
        }
    }

    fn restore_environment(name: &str, value: Option<OsString>) {
        unsafe {
            value.map_or_else(|| env::remove_var(name), |value| env::set_var(name, value));
        }
    }

    fn settings_path(directory: &TempDir) -> PathBuf {
        directory.path().join("settings.toml")
    }

    const SETTINGS: &str = r#"
[llm]
endpoint = "http://llm.example.test"
model = "test-model"

[git_host]
endpoint = "https://git.example.test"
"#;

    fn write_settings(directory: &TempDir) -> PathBuf {
        let path = settings_path(directory);
        fs::write(&path, SETTINGS).expect("settings write");
        path
    }

    fn test_encryption_key(directory: &TempDir) -> String {
        format!("task-3-integration-{}", directory.path().display())
    }

    #[test]
    fn exposes_credential_error_payload_at_public_boundary() {
        let error = ContainerError::Credential(CredentialError::InvalidKey);

        assert!(matches!(
            error,
            ContainerError::Credential(CredentialError::InvalidKey)
        ));
    }

    fn credentials_path(config_home: &Path) -> PathBuf {
        config_home.join("demiurge").join("credentials.sqlite3")
    }

    #[test]
    fn constructs_all_public_providers_from_toml_settings() {
        let _lock = environment_lock().lock().expect("environment lock");
        let settings_directory = TempDir::new().expect("settings directory");
        let xdg_directory = TempDir::new().expect("XDG config directory");
        let home_directory = TempDir::new().expect("home directory");
        let encryption_key = test_encryption_key(&settings_directory);
        let _environment = EnvironmentGuard::set(
            Some(xdg_directory.path()),
            home_directory.path(),
            Some(&encryption_key),
        );

        let container = Container::from_settings_path(write_settings(&settings_directory))
            .expect("container construction");

        let _review_service = container.provide_review_service();
        let _credential_port = container.provide_store_credential_port();
        let _platform_service = container
            .provide_platform_review_service()
            .expect("platform service");
        let _webhook_service = container
            .provide_webhook_review_service()
            .expect("webhook service");
    }

    #[test]
    fn credential_service_delegates_store_request() {
        let _lock = environment_lock().lock().expect("environment lock");
        let settings_directory = TempDir::new().expect("settings directory");
        let xdg_directory = TempDir::new().expect("XDG config directory");
        let home_directory = TempDir::new().expect("home directory");
        let _environment = EnvironmentGuard::set(
            Some(xdg_directory.path()),
            home_directory.path(),
            Some("test-key"),
        );

        let container = Container::from_settings_path(write_settings(&settings_directory))
            .expect("container construction");
        let credential_service = container.provide_store_credential_port();
        let response = execute_store_credential(
            &credential_service,
            "forgejo".to_owned(),
            None,
            "secret".to_owned(),
        )
        .expect("credential store request");

        assert!(response.is_verified());
    }

    #[test]
    fn synchronizes_configured_repositories_during_construction() {
        let _lock = environment_lock().lock().expect("environment lock");
        let settings_directory = TempDir::new().expect("settings directory");
        let xdg_directory = TempDir::new().expect("XDG config directory");
        let home_directory = TempDir::new().expect("home directory");
        let _environment = EnvironmentGuard::set(
            Some(xdg_directory.path()),
            home_directory.path(),
            Some("test-key"),
        );
        let settings = format!("{SETTINGS}\n[[repositories]]\nname = \"owner/repository\"\n");
        fs::write(settings_path(&settings_directory), settings).expect("settings write");

        Container::from_settings_path(settings_path(&settings_directory))
            .expect("container construction");
        let store = SqliteWebhookStateStore::open(credentials_path(xdg_directory.path()))
            .expect("state store");
        assert_eq!(
            store
                .is_configured(&RepositoryPath::new("owner/repository").expect("repository"))
                .expect("repository status"),
            WebhookRepositoryStatus::Configured
        );
    }

    #[test]
    fn uses_home_config_fallback_when_xdg_config_home_is_missing() {
        let _lock = environment_lock().lock().expect("environment lock");
        let settings_directory = TempDir::new().expect("settings directory");
        let home_directory = TempDir::new().expect("home directory");
        let encryption_key = test_encryption_key(&settings_directory);
        let _environment =
            EnvironmentGuard::set(None, home_directory.path(), Some(&encryption_key));
        Container::from_settings_path(write_settings(&settings_directory)).expect("container");

        let fallback_config = home_directory.path().join(".config");
        assert!(credentials_path(&fallback_config).is_file());
    }

    #[test]
    fn rejects_missing_encryption_key_before_opening_credentials() {
        let _lock = environment_lock().lock().expect("environment lock");
        let settings_directory = TempDir::new().expect("settings directory");
        let xdg_directory = TempDir::new().expect("XDG config directory");
        let home_directory = TempDir::new().expect("home directory");
        let _environment =
            EnvironmentGuard::set(Some(xdg_directory.path()), home_directory.path(), None);

        let error = Container::from_settings_path(write_settings(&settings_directory))
            .err()
            .expect("missing key must fail");

        assert!(matches!(error, ContainerError::MissingEncryptionKey));
        assert!(!credentials_path(xdg_directory.path()).exists());
        assert!(!credentials_path(&home_directory.path().join(".config")).exists());
    }

    #[test]
    fn rejects_empty_encryption_key_before_opening_credentials() {
        let _lock = environment_lock().lock().expect("environment lock");
        let settings_directory = TempDir::new().expect("settings directory");
        let xdg_directory = TempDir::new().expect("XDG config directory");
        let home_directory = TempDir::new().expect("home directory");
        let _environment =
            EnvironmentGuard::set(Some(xdg_directory.path()), home_directory.path(), Some(""));

        let error = Container::from_settings_path(write_settings(&settings_directory))
            .err()
            .expect("empty key must fail");

        assert!(matches!(error, ContainerError::MissingEncryptionKey));
        assert!(!credentials_path(xdg_directory.path()).exists());
        assert!(!credentials_path(&home_directory.path().join(".config")).exists());
    }

    #[test]
    fn defers_webhook_secret_requirement_until_runtime_settings() {
        let _lock = environment_lock().lock().expect("environment lock");
        let settings_directory = TempDir::new().expect("settings directory");
        let xdg_directory = TempDir::new().expect("XDG config directory");
        let home_directory = TempDir::new().expect("home directory");
        let _environment = EnvironmentGuard::set(
            Some(xdg_directory.path()),
            home_directory.path(),
            Some("test-key"),
        )
        .with_webhook_secret(None);

        let container = Container::from_settings_path(write_settings(&settings_directory))
            .expect("container should not require webhook secret");

        assert!(matches!(
            container.webhook_runtime_settings(),
            Err(ContainerError::MissingWebhookSecret)
        ));
    }

    #[test]
    fn returns_valid_webhook_runtime_settings() {
        let _lock = environment_lock().lock().expect("environment lock");
        let settings_directory = TempDir::new().expect("settings directory");
        let xdg_directory = TempDir::new().expect("XDG config directory");
        let home_directory = TempDir::new().expect("home directory");
        let _environment = EnvironmentGuard::set(
            Some(xdg_directory.path()),
            home_directory.path(),
            Some("test-key"),
        )
        .with_webhook_secret(Some("webhook-secret"));

        let settings = r#"
[llm]
endpoint = "http://llm.example.test"
model = "test-model"

[git_host]
endpoint = "https://git.example.test"

[daemon]
bind = "127.0.0.1:9090"
path = "/hooks/forgejo"
"#;
        fs::write(settings_path(&settings_directory), settings).expect("settings write");

        let container =
            Container::from_settings_path(settings_path(&settings_directory)).expect("container");
        let runtime_settings = container
            .webhook_runtime_settings()
            .expect("runtime settings");
        assert_eq!(runtime_settings.bind(), "127.0.0.1:9090");
        assert_eq!(runtime_settings.path(), "/hooks/forgejo");
        assert_eq!(runtime_settings.secret(), "webhook-secret");
    }

    #[test]
    fn rejects_empty_webhook_secret() {
        let _lock = environment_lock().lock().expect("environment lock");
        let settings_directory = TempDir::new().expect("settings directory");
        let xdg_directory = TempDir::new().expect("XDG config directory");
        let home_directory = TempDir::new().expect("home directory");
        let _environment = EnvironmentGuard::set(
            Some(xdg_directory.path()),
            home_directory.path(),
            Some("test-key"),
        )
        .with_webhook_secret(Some(""));

        let container = Container::from_settings_path(write_settings(&settings_directory))
            .expect("container should not require webhook secret");

        assert!(matches!(
            container.webhook_runtime_settings(),
            Err(ContainerError::MissingWebhookSecret)
        ));
    }
}
