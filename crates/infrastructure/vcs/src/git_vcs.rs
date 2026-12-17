use std::ffi::OsString;
use std::process::Output;

use ports_outbound::{VcsError, VcsPort};
use value_objects::{NonEmptyText, RepositoryPath, RevisionId, VcsCommandOutput};

use crate::GitCommandExecutor;

pub struct GitVcs {
    executor: GitCommandExecutor,
}

impl GitVcs {
    pub fn new() -> Self {
        Self::with_executor(GitCommandExecutor::new())
    }

    pub fn with_executor(executor: GitCommandExecutor) -> Self {
        Self { executor }
    }

    pub fn with_git_binary(binary: impl Into<OsString>) -> Self {
        Self::with_executor(GitCommandExecutor::with_git_binary(binary))
    }

    fn output_result(output: Output, description: String) -> Result<VcsCommandOutput, VcsError> {
        let result = VcsCommandOutput::new(
            output.status.code(),
            String::from_utf8_lossy(&output.stdout).into_owned(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
        );

        if output.status.success() {
            Ok(result)
        } else {
            Err(VcsError::Provider(format!(
                "{description} failed with exit code {:?}: {}",
                result.exit_code(),
                result.stderr().trim()
            )))
        }
    }

    fn execute(
        &self,
        args: impl IntoIterator<Item = OsString>,
        description: String,
    ) -> Result<VcsCommandOutput, VcsError> {
        self.executor
            .execute(args)
            .and_then(|output| Self::output_result(output, description))
    }
}

impl Default for GitVcs {
    fn default() -> Self {
        Self::new()
    }
}

impl VcsPort for GitVcs {
    fn clone_repository(
        &self,
        source: &NonEmptyText,
        destination: &RepositoryPath,
    ) -> Result<VcsCommandOutput, VcsError> {
        self.execute(
            [
                OsString::from("clone"),
                OsString::from(source.as_str()),
                OsString::from(destination.as_str()),
            ],
            format!("git clone {} {}", source.as_str(), destination.as_str()),
        )
    }

    fn show_differences(
        &self,
        repository: &RepositoryPath,
        base: &RevisionId,
        head: &RevisionId,
    ) -> Result<VcsCommandOutput, VcsError> {
        self.execute(
            [
                OsString::from("-C"),
                OsString::from(repository.as_str()),
                OsString::from("diff"),
                OsString::from(base.as_str()),
                OsString::from(head.as_str()),
            ],
            format!(
                "git -C {} diff {} {}",
                repository.as_str(),
                base.as_str(),
                head.as_str()
            ),
        )
    }

    fn pull_latest_commit(
        &self,
        repository: &RepositoryPath,
    ) -> Result<VcsCommandOutput, VcsError> {
        self.execute(
            [
                OsString::from("-C"),
                OsString::from(repository.as_str()),
                OsString::from("pull"),
                OsString::from("--ff-only"),
            ],
            format!("git -C {} pull --ff-only", repository.as_str()),
        )
    }
}
