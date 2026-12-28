mod tests {
    use std::env;
    use std::ffi::OsString;
    #[cfg(unix)]
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::{LazyLock, Mutex};

    use composition::{Application, CompositionError, ConfigArgs};
    use container::ContainerError;
    use persistence::EncryptedCredentialStore;
    #[cfg(unix)]
    use std::os::unix::ffi::OsStringExt;
    use tempfile::TempDir;

    fn environment_lock() -> &'static Mutex<()> {
        static LOCK: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));
        &LOCK
    }

    struct EnvironmentGuard {
        xdg_config_home: Option<OsString>,
        encryption_key: Option<OsString>,
    }

    impl EnvironmentGuard {
        fn set(xdg_config_home: &Path, encryption_key: &str) -> Self {
            let guard = Self {
                xdg_config_home: env::var_os("XDG_CONFIG_HOME"),
                encryption_key: env::var_os("DEMIURGE_ENCRYPTION_KEY"),
            };

            unsafe {
                env::set_var("XDG_CONFIG_HOME", xdg_config_home);
                env::set_var("DEMIURGE_ENCRYPTION_KEY", encryption_key);
            }

            guard
        }
        fn without_encryption_key(xdg_config_home: &Path) -> Self {
            let guard = Self {
                xdg_config_home: env::var_os("XDG_CONFIG_HOME"),
                encryption_key: env::var_os("DEMIURGE_ENCRYPTION_KEY"),
            };

            unsafe {
                env::set_var("XDG_CONFIG_HOME", xdg_config_home);
                env::remove_var("DEMIURGE_ENCRYPTION_KEY");
            }

            guard
        }
    }

    impl Drop for EnvironmentGuard {
        fn drop(&mut self) {
            unsafe {
                match self.xdg_config_home.take() {
                    Some(value) => env::set_var("XDG_CONFIG_HOME", value),
                    None => env::remove_var("XDG_CONFIG_HOME"),
                }
                match self.encryption_key.take() {
                    Some(value) => env::set_var("DEMIURGE_ENCRYPTION_KEY", value),
                    None => env::remove_var("DEMIURGE_ENCRYPTION_KEY"),
                }
            }
        }
    }

    #[cfg(unix)]
    #[test]
    fn extracts_attached_non_utf8_config_path_from_temp_file() {
        let mut filename = b"demiurge-config-".to_vec();
        filename.extend(std::process::id().to_string().bytes());
        filename.extend([0xff, b'.', b't', b'o', b'm', b'l']);

        let mut path = std::env::temp_dir();
        path.push(OsString::from_vec(filename));
        fs::write(&path, b"config").expect("temporary config file should be created");

        let mut attached_argument = OsString::from("--config=");
        attached_argument.push(path.as_os_str());
        let result = ConfigArgs::extract([
            OsString::from("demiurge"),
            attached_argument,
            OsString::from("review"),
        ]);
        fs::remove_file(&path).expect("temporary config file should be removed");

        let (config_path, forwarded) =
            result.expect("attached non-UTF8 config path should be extracted");
        assert_eq!(config_path, path);
        assert_eq!(
            forwarded,
            [OsString::from("demiurge"), OsString::from("review")]
        );
    }

    #[test]
    fn extracts_config_before_mode_and_removes_global_option() {
        let (path, forwarded) = ConfigArgs::extract([
            "demiurge",
            "--config",
            "/tmp/settings.toml",
            "review",
            "--repository",
            "acme/demo",
        ])
        .expect("config arguments should parse");

        assert_eq!(path, PathBuf::from("/tmp/settings.toml"));
        assert_eq!(
            forwarded,
            ["demiurge", "review", "--repository", "acme/demo"]
        );
    }

    #[test]
    fn extracts_config_after_mode_and_preserves_other_arguments() {
        let (path, forwarded) = ConfigArgs::extract([
            "demiurge",
            "review",
            "--repository",
            "acme/demo",
            "--config",
            "/tmp/settings.toml",
        ])
        .expect("config arguments should parse");

        assert_eq!(path, PathBuf::from("/tmp/settings.toml"));
        assert_eq!(
            forwarded,
            ["demiurge", "review", "--repository", "acme/demo"]
        );
    }

    #[test]
    fn defaults_config_path_when_option_is_absent() {
        let (path, forwarded) =
            ConfigArgs::extract(["demiurge", "review"]).expect("default config path");

        assert_eq!(path, PathBuf::from(".config/demiurge/config.toml"));
        assert_eq!(forwarded, ["demiurge", "review"]);
    }

    #[test]
    fn rejects_config_option_without_a_path() {
        let result = ConfigArgs::extract(["demiurge", "--config"]);

        assert!(result.is_err());
    }

    #[test]
    fn rejects_attached_option_like_config_paths() {
        for argument in ["--config=--help", "--config=--config"] {
            let result = ConfigArgs::extract(["demiurge", argument]);

            assert!(
                matches!(result, Err(CompositionError::MissingConfigPath)),
                "{argument} must not be consumed as a config path"
            );
        }
    }

    #[test]
    fn rejects_option_like_config_paths() {
        for option in ["--help", "--config"] {
            let result = ConfigArgs::extract(["demiurge", "--config", option]);

            assert!(
                matches!(result, Err(CompositionError::MissingConfigPath)),
                "{option} must not be consumed as a config path"
            );
        }
    }

    #[test]
    fn rejects_empty_separate_config_path() {
        let result = ConfigArgs::extract(["demiurge", "--config", ""]);

        assert!(matches!(result, Err(CompositionError::MissingConfigPath)));
    }
    #[cfg(unix)]
    #[test]
    fn rejects_invalid_utf8_option_like_config_paths() {
        let invalid_path = OsString::from_vec(vec![b'-', 0xff]);

        let separate_result = ConfigArgs::extract([
            OsString::from("demiurge"),
            OsString::from("--config"),
            invalid_path.clone(),
        ]);
        assert!(matches!(
            separate_result,
            Err(CompositionError::MissingConfigPath)
        ));

        let mut attached_argument = OsString::from("--config=");
        attached_argument.push(invalid_path);
        let attached_result = ConfigArgs::extract([OsString::from("demiurge"), attached_argument]);
        assert!(matches!(
            attached_result,
            Err(CompositionError::MissingConfigPath)
        ));
    }

    #[test]
    fn rejects_duplicate_config_options() {
        let result = ConfigArgs::extract([
            "demiurge",
            "--config",
            "/tmp/first.toml",
            "review",
            "--config",
            "/tmp/second.toml",
        ]);

        assert!(result.is_err());
    }

    #[test]
    fn review_help_runs_without_loading_a_settings_file() {
        Application::from_arguments(["demiurge", "review", "--help"])
            .expect("help arguments should parse")
            .run()
            .expect("help should not require a settings file");
    }
    #[test]
    fn review_help_ignores_config_before_mode() {
        Application::from_arguments(["demiurge", "--config", "settings.toml", "review", "--help"])
            .expect("help arguments should parse")
            .run()
            .expect("help should not load the settings file");
    }

    #[test]
    fn review_help_ignores_config_after_mode() {
        Application::from_arguments(["demiurge", "review", "--config", "settings.toml", "--help"])
            .expect("help arguments should parse")
            .run()
            .expect("help should not load the settings file");
    }

    #[test]
    fn daemon_help_is_not_parsed_as_review_help() {
        let application = Application::from_arguments(["demiurge", "daemon", "--help"])
            .expect("daemon help arguments should parse");

        assert!(matches!(
            application.run(),
            Err(CompositionError::Container(_))
        ));
    }

    #[test]
    fn tui_help_is_not_parsed_as_review_help() {
        let application = Application::from_arguments(["demiurge", "tui", "--help"])
            .expect("TUI help arguments should parse");

        assert!(matches!(
            application.run(),
            Err(CompositionError::Container(_))
        ));
    }

    #[test]
    fn store_credential_dispatches_through_container_service_and_persists_credential() {
        let _lock = environment_lock().lock().expect("environment lock");
        let settings_directory = TempDir::new().expect("settings directory");
        let xdg_directory = TempDir::new().expect("XDG config directory");
        let settings_path = settings_directory.path().join("settings.toml");
        std::fs::write(
            &settings_path,
            r#"
[llm]
endpoint = "http://llm.example.test"
model = "test-model"

[git_host]
endpoint = "https://git.example.test"
"#,
        )
        .expect("settings write");
        let _environment = EnvironmentGuard::set(xdg_directory.path(), "composition-test-key");

        let application = Application::from_arguments([
            OsString::from("demiurge"),
            OsString::from("--config"),
            settings_path.as_os_str().to_owned(),
            OsString::from("store-credential"),
            OsString::from("--provider"),
            OsString::from("forgejo"),
            OsString::from("--repository"),
            OsString::from("acme/demo"),
            OsString::from("--credential"),
            OsString::from("secret"),
        ])
        .expect("store-credential arguments should parse");

        application.run().expect("store-credential should succeed");

        let db_path = xdg_directory
            .path()
            .join("demiurge")
            .join("credentials.sqlite3");
        let store = EncryptedCredentialStore::open(&db_path, "composition-test-key")
            .expect("credential store should be openable");
        // Read back through persistence to prove the full composition path stored the value.
        let retrieved = store
            .get("forgejo", Some("acme/demo"))
            .expect("credential read")
            .expect("stored credential should be present");
        assert_eq!(
            retrieved, "secret",
            "stored credential must round-trip through the composition root"
        );
    }

    #[test]
    fn store_credential_requires_encryption_key() {
        let _lock = environment_lock().lock().expect("environment lock");
        let settings_directory = TempDir::new().expect("settings directory");
        let xdg_directory = TempDir::new().expect("XDG config directory");
        let settings_path = settings_directory.path().join("settings.toml");
        std::fs::write(
            &settings_path,
            r#"
[llm]
endpoint = "http://llm.example.test"
model = "test-model"

[git_host]
endpoint = "https://git.example.test"
"#,
        )
        .expect("settings write");
        let _environment = EnvironmentGuard::without_encryption_key(xdg_directory.path());

        let application = Application::from_arguments([
            OsString::from("demiurge"),
            OsString::from("--config"),
            settings_path.as_os_str().to_owned(),
            OsString::from("store-credential"),
            OsString::from("--provider"),
            OsString::from("forgejo"),
            OsString::from("--credential"),
            OsString::from("secret"),
        ])
        .expect("store-credential arguments should parse");

        let result = application.run();

        assert!(matches!(
            result,
            Err(CompositionError::Container(
                ContainerError::MissingEncryptionKey
            ))
        ));
    }

    #[test]
    fn invalid_mode_is_reported_before_loading_settings() {
        let application = Application::from_arguments([
            "demiurge",
            "--config",
            "/definitely/missing/settings.toml",
            "invalid",
        ])
        .expect("arguments should parse");

        let result = application.run();

        assert!(matches!(result, Err(CompositionError::InvalidMode)));
    }

    #[test]
    fn missing_mode_is_reported_before_loading_settings() {
        let application = Application::from_arguments([
            "demiurge",
            "--config",
            "/definitely/missing/settings.toml",
        ])
        .expect("arguments should parse");

        let result = application.run();

        assert!(matches!(result, Err(CompositionError::InvalidMode)));
    }
}
