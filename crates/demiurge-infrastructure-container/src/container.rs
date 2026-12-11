pub struct Container;

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::TempDir;

    use crate::settings::Settings;

    #[test]
    fn sibling_module_can_load_settings() {
        let directory = TempDir::new().expect("temporary directory");
        let path = directory.path().join("settings.toml");
        fs::write(
            &path,
            r#"
[llm]
endpoint = "http://localhost:8080"
model = "default"

[git_host]
endpoint = "https://forgejo.example"
"#,
        )
        .expect("settings write");

        let settings = Settings::load(path).expect("settings load");

        assert_eq!(settings.llm.endpoint, "http://localhost:8080");
        assert_eq!(settings.llm.model, "default");
        assert_eq!(settings.git_host.endpoint, "https://forgejo.example");
    }
}
