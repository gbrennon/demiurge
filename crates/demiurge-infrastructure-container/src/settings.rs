use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::errors::ContainerError;

#[derive(Deserialize)]
pub(crate) struct Settings {
    pub(crate) llm: schema::LlmSettings,
    pub(crate) git_host: schema::GitHostSettings,
}

mod schema {
    use serde::Deserialize;

    #[derive(Deserialize)]
    pub(crate) struct LlmSettings {
        pub(crate) endpoint: String,
        pub(crate) model: String,
    }

    #[derive(Deserialize)]
    pub(crate) struct GitHostSettings {
        pub(crate) endpoint: String,
    }
}

impl Settings {
    pub(crate) fn load(path: impl AsRef<Path>) -> Result<Self, ContainerError> {
        let contents = fs::read_to_string(path).map_err(ContainerError::Io)?;
        toml::from_str(&contents).map_err(ContainerError::Toml)
    }
}
#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::TempDir;

    use super::Settings;
    use crate::errors::ContainerError;

    fn settings_path(directory: &TempDir) -> std::path::PathBuf {
        directory.path().join("settings.toml")
    }

    #[test]
    fn loads_valid_settings() {
        let directory = TempDir::new().expect("temporary directory");
        fs::write(
            settings_path(&directory),
            r#"
[llm]
endpoint = "http://127.0.0.1:8080"
model = "default"

[git_host]
endpoint = "https://codeberg.org"
"#,
        )
        .expect("settings write");

        let settings = Settings::load(settings_path(&directory)).expect("settings load");

        assert_eq!(settings.llm.endpoint, "http://127.0.0.1:8080");
        assert_eq!(settings.llm.model, "default");
        assert_eq!(settings.git_host.endpoint, "https://codeberg.org");
    }

    #[test]
    fn maps_missing_settings_file_to_io_error() {
        let directory = TempDir::new().expect("temporary directory");

        let error = match Settings::load(settings_path(&directory)) {
            Ok(_) => panic!("missing file must fail"),
            Err(error) => error,
        };

        assert!(matches!(error, ContainerError::Io(_)));
    }

    #[test]
    fn maps_invalid_toml_to_toml_error() {
        let directory = TempDir::new().expect("temporary directory");
        fs::write(settings_path(&directory), "[llm\n").expect("settings write");

        let error = match Settings::load(settings_path(&directory)) {
            Ok(_) => panic!("invalid TOML must fail"),
            Err(error) => error,
        };

        assert!(matches!(error, ContainerError::Toml(_)));
    }
}
