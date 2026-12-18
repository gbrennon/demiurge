mod tests {
    use std::env;
    use std::ffi::OsString;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::{Mutex, OnceLock};

    use container::{Container, ContainerError, CredentialError};
    use tempfile::TempDir;

    fn environment_lock() -> &'static Mutex<()> {
        static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
        LOCK.get_or_init(|| Mutex::new(()))
    }

    struct EnvironmentGuard {
        xdg_config_home: Option<OsString>,
        home: Option<OsString>,
        encryption_key: Option<OsString>,
    }

    impl EnvironmentGuard {
        fn set(xdg_config_home: Option<&Path>, home: &Path, encryption_key: Option<&str>) -> Self {
            let guard = Self {
                xdg_config_home: env::var_os("XDG_CONFIG_HOME"),
                home: env::var_os("HOME"),
                encryption_key: env::var_os("DEMIURGE_ENCRYPTION_KEY"),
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

    impl Drop for EnvironmentGuard {
        fn drop(&mut self) {
            restore_environment("XDG_CONFIG_HOME", self.xdg_config_home.take());
            restore_environment("HOME", self.home.take());
            restore_environment("DEMIURGE_ENCRYPTION_KEY", self.encryption_key.take());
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

    fn write_settings(directory: &TempDir) -> PathBuf {
        let path = settings_path(directory);
        fs::write(
            &path,
            r#"
[llm]
endpoint = "http://llm.example.test"
model = "test-model"

[git_host]
endpoint = "https://git.example.test"
"#,
        )
        .expect("settings write");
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

        let _llm = container.provide_llm();
        let _git_host = container.provide_git_host();
        let _vcs = container.provide_vcs();
        let _review_service = container.provide_review_service();
        let _candidate_service = container.provide_discover_review_candidates_service();
        let _plan_service = container.provide_plan_review_service();
        let _execute_service = container.provide_execute_review_service();
        assert!(credentials_path(xdg_directory.path()).is_file());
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
}
