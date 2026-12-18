#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepositoryOperationResult {
    exit_code: Option<i32>,
    stdout: String,
    stderr: String,
}

impl RepositoryOperationResult {
    pub fn new(exit_code: Option<i32>, stdout: String, stderr: String) -> Self {
        Self {
            exit_code,
            stdout,
            stderr,
        }
    }

    pub fn exit_code(&self) -> Option<i32> {
        self.exit_code
    }

    pub fn stdout(&self) -> &str {
        &self.stdout
    }

    pub fn stderr(&self) -> &str {
        &self.stderr
    }
}
