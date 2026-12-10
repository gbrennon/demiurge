mod tests {
    use std::{env, process::Command};

    struct LlamaCppReview;

    impl LlamaCppReview {
        fn run(&self) {
            if env::var("DEMIURGE_LLAMA_CPP_E2E").as_deref() != Ok("1") {
                return;
            }

            let endpoint = env::var("DEMIURGE_LLM_ENDPOINT")
                .unwrap_or_else(|_| "http://192.168.0.2:8080".to_owned());
            let output = Command::new(env!("CARGO_BIN_EXE_demiurge"))
                .args([
                    "review",
                    "--repository",
                    "acme/demo",
                    "--pull-request",
                    "7",
                    "--title",
                    "Improve review",
                    "--diff",
                    "@@ -1 +1 @@",
                ])
                .env("DEMIURGE_LLM_ENDPOINT", endpoint)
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
