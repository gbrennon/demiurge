use std::ffi::OsString;
use std::process::Output;

use ports_outbound::{RepositoryError, RepositoryPort};
use value_objects::{NonEmptyText, RepositoryOperationResult, RepositoryPath, RevisionId};

use crate::GitCommandExecutor;

pub struct GitVcs {
    executor: GitCommandExecutor,
}

impl GitVcs {
    pub fn new(executor: GitCommandExecutor) -> Self {
        Self { executor }
    }

    fn output_result(
        output: Output,
        description: String,
    ) -> Result<RepositoryOperationResult, RepositoryError> {
        let result = RepositoryOperationResult::new(
            output.status.code(),
            String::from_utf8_lossy(&output.stdout).into_owned(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
        );

        match output.status.success() {
            true => Ok(result),
            false => Err(RepositoryError::Provider(format!(
                "{description} failed with exit code {:?}: {}",
                result.exit_code(),
                result.stderr().trim()
            ))),
        }
    }

    fn execute(
        &self,
        args: impl IntoIterator<Item = OsString>,
        description: String,
    ) -> Result<RepositoryOperationResult, RepositoryError> {
        self.executor
            .execute(args)
            .and_then(|output| Self::output_result(output, description))
    }
}

impl RepositoryPort for GitVcs {
    fn clone_repository(
        &self,
        source: &NonEmptyText,
        destination: &RepositoryPath,
    ) -> Result<RepositoryOperationResult, RepositoryError> {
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
    ) -> Result<RepositoryOperationResult, RepositoryError> {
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
    ) -> Result<RepositoryOperationResult, RepositoryError> {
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
