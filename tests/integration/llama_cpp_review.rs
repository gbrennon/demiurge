mod tests {
    use std::{
        env,
        process::Command,
        time::{SystemTime, UNIX_EPOCH},
    };
    use tempfile::TempDir;

    struct LlamaCppReview;

    impl LlamaCppReview {
        fn run(&self) {
            if env::var("DEMIURGE_LLAMA_CPP_E2E").as_deref() != Ok("1") {
                return;
            }

            let temporary_directory = TempDir::new().expect("temporary directory");
            let config_path = temporary_directory.path().join("settings.toml");
            let encryption_key = format!(
                "llama-cpp-test-{}",
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .expect("system clock")
                    .as_nanos()
            );
            let endpoint = env::var("DEMIURGE_LLAMA_CPP_ENDPOINT")
                .unwrap_or_else(|_| "http://192.168.0.2:8080".to_owned());
            std::fs::write(
                &config_path,
                format!(
                    r#"
[llm]
endpoint = "{endpoint}"
model = "default"

[git_host]
endpoint = "https://codeberg.org"
"#
                ),
            )
            .expect("settings write");
            let output = Command::new(env!("CARGO_BIN_EXE_demiurge"))
                .args([
                    "review",
                    "--config",
                    config_path.to_str().expect("config path"),
                    "--repository",
                    "acme/demo",
                    "--pull-request",
                    "7",
                    "--title",
                    "Improve review",
                    "--diff",
                    "@@ -1 +1 @@",
                ])
                .env("DEMIURGE_ENCRYPTION_KEY", encryption_key)
                .env("XDG_CONFIG_HOME", temporary_directory.path())
                .output()
                .expect("launch demiurge binary");

            assert!(
                output.status.success(),
                "demiurge exited unsuccessfully: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(
                !String::from_utf8_lossy(&output.stdout).trim().is_empty(),
                "review output should not be empty"
            );
        }
    }

    #[test]
    fn reviews_pull_request_with_llama_cpp() {
        LlamaCppReview.run();
    }
}
