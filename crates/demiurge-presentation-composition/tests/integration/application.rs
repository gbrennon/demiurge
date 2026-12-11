mod tests {
    use std::path::PathBuf;

    use demiurge_presentation_composition::{Application, ConfigArgs};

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
        Application::from_iter(["demiurge", "review", "--help"])
            .expect("help arguments should parse")
            .run()
            .expect("help should not require a settings file");
    }
    #[test]
    fn review_help_ignores_config_before_mode() {
        Application::from_iter(["demiurge", "--config", "settings.toml", "review", "--help"])
            .expect("help arguments should parse")
            .run()
            .expect("help should not load the settings file");
    }

    #[test]
    fn review_help_ignores_config_after_mode() {
        Application::from_iter(["demiurge", "review", "--config", "settings.toml", "--help"])
            .expect("help arguments should parse")
            .run()
            .expect("help should not load the settings file");
    }
}
