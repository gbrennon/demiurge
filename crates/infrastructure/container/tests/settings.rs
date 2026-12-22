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

    fn configure_environment(directory: &TempDir) -> TempDir {
        let config = TempDir::new().expect("config directory");
        unsafe {
            env::set_var("XDG_CONFIG_HOME", config.path());
            env::set_var(
                "DEMIURGE_ENCRYPTION_KEY",
                format!("settings-test-{}", directory.path().display()),
            );
            env::remove_var("DEMIURGE_WEBHOOK_SECRET");
        }
        config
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
        assert_eq!(
            container
                .webhook_runtime_settings()
                .expect("runtime settings"),
            (
                "127.0.0.1:9090".to_owned(),
                "/hooks/forgejo".to_owned(),
                "settings-secret".to_owned(),
            )
        );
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
        assert_eq!(
            container
                .webhook_runtime_settings()
                .expect("runtime settings"),
            (
                "127.0.0.1:8080".to_owned(),
                "/webhooks/forgejo".to_owned(),
                "settings-secret".to_owned(),
            )
        );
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
