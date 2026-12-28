#[cfg(test)]
mod tests {
    use std::env;
    use std::fs;
    use std::sync::{Mutex, OnceLock};

    use container::{Container, ContainerError};
    use tempfile::TempDir;

    fn environment_lock() -> &'static Mutex<()> {
        static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
        LOCK.get_or_init(|| Mutex::new(()))
    }

    fn settings_path(directory: &TempDir) -> std::path::PathBuf {
        directory.path().join("settings.toml")
    }

    fn write_settings(directory: &TempDir, repositories: &str, daemon: &str) -> std::path::PathBuf {
        let contents = format!(
            r#"
[llm]
endpoint = "http://llm.example.test"
model = "test-model"

[git_host]
endpoint = "https://git.example.test"
{daemon}
{repositories}
"#
        );
        let path = settings_path(directory);
        fs::write(&path, contents).expect("settings write");
        path
    }

    struct EnvironmentGuard {
        config: TempDir,
        xdg_config_home: Option<std::ffi::OsString>,
        home: Option<std::ffi::OsString>,
        encryption_key: Option<std::ffi::OsString>,
        webhook_secret: Option<std::ffi::OsString>,
    }

    impl Drop for EnvironmentGuard {
        fn drop(&mut self) {
            unsafe {
                match &self.xdg_config_home {
                    Some(value) => env::set_var("XDG_CONFIG_HOME", value),
                    None => env::remove_var("XDG_CONFIG_HOME"),
                }
                match &self.home {
                    Some(value) => env::set_var("HOME", value),
                    None => env::remove_var("HOME"),
                }
                match &self.encryption_key {
                    Some(value) => env::set_var("DEMIURGE_ENCRYPTION_KEY", value),
                    None => env::remove_var("DEMIURGE_ENCRYPTION_KEY"),
                }
                match &self.webhook_secret {
                    Some(value) => env::set_var("DEMIURGE_WEBHOOK_SECRET", value),
                    None => env::remove_var("DEMIURGE_WEBHOOK_SECRET"),
                }
            }
        }
    }

    fn configure_environment(directory: &TempDir) -> EnvironmentGuard {
        let config = TempDir::new().expect("config directory");
        let guard = EnvironmentGuard {
            config,
            xdg_config_home: env::var_os("XDG_CONFIG_HOME"),
            home: env::var_os("HOME"),
            encryption_key: env::var_os("DEMIURGE_ENCRYPTION_KEY"),
            webhook_secret: env::var_os("DEMIURGE_WEBHOOK_SECRET"),
        };
        unsafe {
            env::set_var("XDG_CONFIG_HOME", guard.config.path());
            env::set_var(
                "DEMIURGE_ENCRYPTION_KEY",
                format!("settings-test-{}", directory.path().display()),
            );
            env::remove_var("DEMIURGE_WEBHOOK_SECRET");
        }
        guard
    }

    #[test]
    fn maps_missing_settings_file_to_io_error() {
        let directory = TempDir::new().expect("temporary directory");

        let error = match Container::from_settings_path(settings_path(&directory)) {
            Ok(_) => panic!("missing file must fail"),
            Err(error) => error,
        };

        assert!(matches!(error, ContainerError::Io(_)));
    }

    #[test]
    fn maps_invalid_toml_to_toml_error() {
        let directory = TempDir::new().expect("temporary directory");
        fs::write(settings_path(&directory), "[llm\n").expect("settings write");

        let error = match Container::from_settings_path(settings_path(&directory)) {
            Ok(_) => panic!("invalid TOML must fail"),
            Err(error) => error,
        };

        assert!(matches!(error, ContainerError::Toml(_)));
    }

    #[test]
    fn accepts_valid_repository_list() {
        let _lock = environment_lock().lock().expect("environment lock");
        let directory = TempDir::new().expect("settings directory");
        let _config = configure_environment(&directory);

        Container::from_settings_path(write_settings(
            &directory,
            "[[repositories]]\nname = \"acme/demo\"",
            "",
        ))
        .expect("valid repository list");
    }

    #[test]
    fn accepts_missing_repository_list() {
        let _lock = environment_lock().lock().expect("environment lock");
        let directory = TempDir::new().expect("settings directory");
        let _config = configure_environment(&directory);

        Container::from_settings_path(write_settings(&directory, "", ""))
            .expect("missing repositories defaults to empty");
    }

    #[test]
    fn rejects_invalid_repository_names() {
        let _lock = environment_lock().lock().expect("environment lock");
        let directory = TempDir::new().expect("settings directory");
        let _config = configure_environment(&directory);

        for repository in [
            "demo",
            "/demo",
            "acme/",
            "acme/demo/extra",
            "   /demo",
            "acme/   ",
        ] {
            let error = match Container::from_settings_path(write_settings(
                &directory,
                &format!("[[repositories]]\nname = \"{repository}\""),
                "",
            )) {
                Ok(_) => panic!("invalid repository must fail"),
                Err(error) => error,
            };
            assert!(matches!(error, ContainerError::InvalidSettings(_)));
        }
    }

    #[test]
    fn parses_daemon_bind_and_path() {
        let _lock = environment_lock().lock().expect("environment lock");
        let directory = TempDir::new().expect("settings directory");
        let _config = configure_environment(&directory);
        unsafe {
            env::set_var("DEMIURGE_WEBHOOK_SECRET", "settings-secret");
        }

        let container = Container::from_settings_path(write_settings(
            &directory,
            "",
            "[daemon]\nbind = \"127.0.0.1:9090\"\npath = \"/hooks/forgejo\"",
        ))
        .expect("container");
        let runtime_settings = container
            .webhook_runtime_settings()
            .expect("runtime settings");
        assert_eq!(runtime_settings.bind(), "127.0.0.1:9090");
        assert_eq!(runtime_settings.path(), "/hooks/forgejo");
        assert_eq!(runtime_settings.secret(), "settings-secret");
    }

    #[test]
    fn default_daemon_settings_are_used_when_section_is_missing() {
        let _lock = environment_lock().lock().expect("environment lock");
        let directory = TempDir::new().expect("settings directory");
        let _config = configure_environment(&directory);
        unsafe {
            env::set_var("DEMIURGE_WEBHOOK_SECRET", "settings-secret");
        }

        let container =
            Container::from_settings_path(write_settings(&directory, "", "")).expect("container");
        let runtime_settings = container
            .webhook_runtime_settings()
            .expect("runtime settings");
        assert_eq!(runtime_settings.bind(), "127.0.0.1:8080");
        assert_eq!(runtime_settings.path(), "/webhooks/forgejo");
        assert_eq!(runtime_settings.secret(), "settings-secret");
    }

    #[test]
    fn rejects_invalid_daemon_bind_and_path() {
        let _lock = environment_lock().lock().expect("environment lock");
        for daemon in [
            "[daemon]\nbind = \"invalid\"\npath = \"/hooks\"",
            "[daemon]\nbind = \"127.0.0.1:8080\"\npath = \"relative\"",
            "[daemon]\nbind = \"127.0.0.1:8080\"\npath = \"\"",
        ] {
            let directory = TempDir::new().expect("settings directory");
            let _config = configure_environment(&directory);
            let error = match Container::from_settings_path(write_settings(&directory, "", daemon))
            {
                Ok(_) => panic!("invalid daemon settings must fail"),
                Err(error) => error,
            };
            assert!(matches!(error, ContainerError::InvalidSettings(_)));
        }
    }
}
