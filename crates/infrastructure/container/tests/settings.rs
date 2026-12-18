#[cfg(test)]
mod tests {
    use std::fs;

    use container::{Container, ContainerError};
    use tempfile::TempDir;

    fn settings_path(directory: &TempDir) -> std::path::PathBuf {
        directory.path().join("settings.toml")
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
}
